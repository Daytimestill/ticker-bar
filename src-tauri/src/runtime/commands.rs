use std::{collections::HashMap, sync::atomic::Ordering, time::UNIX_EPOCH};

use tauri::{AppHandle, State};
use time::{OffsetDateTime, UtcOffset};

use crate::{
    AlertRule, AppConfig, CONFIG_SCHEMA_VERSION, ConnectionState, PortfolioSummary, ProviderKind,
    QuickViewSnapshot, StockSearchResult, TencentQuoteProvider, alerts::build_notification,
    build_quick_view_snapshot, render_tray_title_with_portfolio, save_config, summarize_portfolio,
};

use super::{
    MAX_REFRESH_INTERVAL_MS, MIN_REFRESH_INTERVAL_MS, RefreshStatus, RuntimeState,
    alert_dispatch::send_notification,
    current_timestamp, display_connection,
    macos_hotkey::rebind_quick_view_shortcut,
    quick_view_window::hide_quick_view as hide_quick_view_window,
    refresh::refresh_once,
    tray::{configure_launch_at_login, show_settings, update_tray},
};

#[tauri::command]
pub(super) fn get_config(state: State<'_, RuntimeState>) -> Result<AppConfig, String> {
    state
        .config
        .read()
        .map(|config| config.clone())
        .map_err(|_| "无法读取设置：内部状态已损坏".to_owned())
}

#[tauri::command]
pub(super) fn get_quick_view_snapshot(
    state: State<'_, RuntimeState>,
) -> Result<QuickViewSnapshot, String> {
    let config = state
        .config
        .read()
        .map_err(|_| "无法读取速览：设置状态已损坏".to_owned())?;
    let quotes = state
        .quotes
        .read()
        .map_err(|_| "无法读取速览：行情状态已损坏".to_owned())?;
    let transport = *state
        .transport
        .read()
        .map_err(|_| "无法读取速览：连接状态已损坏".to_owned())?;
    let refresh = state
        .refresh_status
        .read()
        .map_err(|_| "无法读取速览：刷新状态已损坏".to_owned())?;
    Ok(build_quick_view_snapshot(
        &config,
        &quotes,
        transport,
        refresh.last_success_at.clone(),
        refresh.last_error.clone(),
    ))
}

#[tauri::command]
pub(super) fn hide_quick_view(app: AppHandle) -> Result<(), String> {
    hide_quick_view_window(&app).map_err(|error| error.to_string())
}

#[tauri::command]
pub(super) fn open_settings(app: AppHandle) -> Result<(), String> {
    show_settings(&app).map_err(|error| error.to_string())?;
    hide_quick_view_window(&app).map_err(|error| error.to_string())
}

#[tauri::command]
pub(super) fn preview_title(
    state: State<'_, RuntimeState>,
    config: AppConfig,
) -> Result<String, String> {
    config.validate().map_err(|error| error.to_string())?;
    let Some(active) = config.active() else {
        return Ok("行情加载中…".into());
    };
    let quotes = state
        .quotes
        .read()
        .map_err(|_| "无法预览：行情状态已损坏".to_owned())?;
    let Some(update) = quotes.get(active.symbol.trim()) else {
        return Ok(if quotes.is_empty() {
            "行情加载中…".into()
        } else {
            "保存后加载行情".into()
        });
    };
    let transport = *state
        .transport
        .read()
        .map_err(|_| "无法预览：连接状态已损坏".to_owned())?;
    let connection = display_connection(transport, Some(update.connection));
    let portfolio = summarize_portfolio(&config.stocks, |symbol| {
        quotes.get(symbol).map(|update| &update.quote)
    });

    render_tray_title_with_portfolio(
        &update.quote,
        active.position.as_ref(),
        &portfolio,
        &config.display,
        &connection,
    )
    .map_err(|error| error.to_string())
}

/// 设置页持仓分区的实时收益与合计。
/// 和 preview_title 一样接收「编辑中」的配置，让还没保存的数量/成本立刻反映出来。
#[tauri::command]
pub(super) fn preview_portfolio(
    state: State<'_, RuntimeState>,
    config: AppConfig,
) -> Result<PortfolioSummary, String> {
    let quotes = state
        .quotes
        .read()
        .map_err(|_| "无法统计持仓：行情状态已损坏".to_owned())?;
    Ok(summarize_portfolio(&config.stocks, |symbol| {
        quotes.get(symbol).map(|update| &update.quote)
    }))
}

/// 试发一条提醒通知，用来验证整条通知链路（尤其是系统通知权限）。
///
/// 休市时提醒本就不会触发——那份不动的收盘价会天天满足条件、反复轰炸，
/// 所以判定只在交易中/延迟时进行。于是需要这个入口：它跳过穿越判定，
/// 但文案组装、静默开关与发送路径都与真实触发完全一致。
#[tauri::command]
pub(super) fn send_test_alert(
    app: AppHandle,
    state: State<'_, RuntimeState>,
    rule: AlertRule,
) -> Result<(), String> {
    let config = state
        .config
        .read()
        .map_err(|_| "无法试发：设置状态已损坏".to_owned())?;
    let stock = config
        .stocks
        .iter()
        .find(|stock| stock.symbol.trim() == rule.symbol.trim())
        .ok_or_else(|| format!("找不到股票 {}，请先保存设置", rule.symbol))?;

    // 取值固定用阈值，不用当前行情。
    //
    // 默认文案是「当前 X，已≥ Y」——这句只有在真实触发那一刻才成立。
    // 试发跳过穿越判定，此刻的行情多半离阈值还远，喂当前值就会发出
    // 「当前 -1.82%，已≥ 3.00%」这种自相矛盾的通知。
    // 用阈值等于模拟「刚刚触发」的瞬间，看到的正是将来真会收到的那条。
    let notification = build_notification(&rule, stock, rule.threshold);
    send_notification(&app, &notification).map_err(|error| {
        format!("通知发送失败，请到 系统设置 → 通知 里允许 TickerBar 发送通知：{error}")
    })
}

/// 版本与构建时间，用于确认「装的到底是不是刚打的那个包」。
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct AppInfo {
    version: String,
    built_at: Option<String>,
}

/// 取可执行文件的修改时间当作构建时间：不需要在 build.rs 里埋时间戳，
/// 覆盖安装后必然变化，正好回答「这个包是不是新的」。
fn executable_built_at() -> Option<String> {
    let executable = std::env::current_exe().ok()?;
    let modified = std::fs::metadata(executable).ok()?.modified().ok()?;
    let seconds = modified.duration_since(UNIX_EPOCH).ok()?.as_secs() as i64;
    let offset = OffsetDateTime::now_local()
        .map(|now| now.offset())
        .unwrap_or(UtcOffset::UTC);
    let stamp = OffsetDateTime::from_unix_timestamp(seconds)
        .ok()?
        .to_offset(offset);
    Some(format!(
        "{:02}-{:02} {:02}:{:02}",
        stamp.month() as u8,
        stamp.day(),
        stamp.hour(),
        stamp.minute()
    ))
}

#[tauri::command]
pub(super) fn get_app_info() -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        built_at: executable_built_at(),
    }
}

#[tauri::command]
pub(super) fn get_first_run(state: State<'_, RuntimeState>) -> bool {
    state.first_run.load(Ordering::Relaxed)
}

#[tauri::command]
pub(super) fn dismiss_first_run(state: State<'_, RuntimeState>) {
    state.first_run.store(false, Ordering::Relaxed);
}

#[tauri::command]
pub(super) fn get_refresh_status(state: State<'_, RuntimeState>) -> Result<RefreshStatus, String> {
    state
        .refresh_status
        .read()
        .map(|status| status.clone())
        .map_err(|_| "无法读取刷新状态：内部状态已损坏".to_owned())
}

#[tauri::command]
pub(super) async fn search_stocks(
    state: State<'_, RuntimeState>,
    query: String,
) -> Result<Vec<StockSearchResult>, String> {
    state
        .tencent_provider
        .search_stocks(&query)
        .await
        .map_err(|error| error.to_string())
}

fn normalized_symbols(config: &AppConfig) -> Vec<String> {
    let mut symbols: Vec<String> = config
        .stocks
        .iter()
        .map(|stock| stock.symbol.trim().to_ascii_uppercase())
        .collect();
    symbols.sort();
    symbols
}

fn only_appearance_changed(saved: &AppConfig, draft: &AppConfig) -> bool {
    saved.appearance != draft.appearance
        && &AppConfig {
            appearance: draft.appearance,
            ..saved.clone()
        } == draft
}

#[tauri::command]
pub(super) async fn save_user_config(
    app: AppHandle,
    state: State<'_, RuntimeState>,
    mut config: AppConfig,
) -> Result<AppConfig, String> {
    config.schema_version = CONFIG_SCHEMA_VERSION;
    config.tray_throttle_ms = config
        .tray_throttle_ms
        .clamp(MIN_REFRESH_INTERVAL_MS, MAX_REFRESH_INTERVAL_MS);
    if config.provider == ProviderKind::Tencent {
        for stock in &mut config.stocks {
            stock.symbol = TencentQuoteProvider::canonical_symbol(&stock.symbol).map_err(|_| {
                format!("无法识别股票代码 {}，请从搜索结果中选择股票", stock.symbol)
            })?;
        }
    }
    config.validate().map_err(|error| error.to_string())?;

    let stored_config = {
        let mut saved = state
            .config
            .write()
            .map_err(|_| "无法保存设置：内部状态已损坏".to_owned())?;
        if only_appearance_changed(&saved, &config) {
            // 换主题不需要联网，也不需要重设登录启动或全局快捷键。
            save_config(&state.config_path, &config).map_err(|error| error.to_string())?;
            *saved = config.clone();
            return Ok(config);
        }
        saved.clone()
    };
    let quote_identity_changed = stored_config.provider != config.provider
        || normalized_symbols(&stored_config) != normalized_symbols(&config);

    // P0：股票列表变化时先批量验证全部行情，失败则不落盘、保留原配置。
    let prefetched = if quote_identity_changed && config.provider == ProviderKind::Tencent {
        let results = state
            .tencent_provider
            .next_quotes(&config.stocks, current_timestamp())
            .await
            .map_err(|error| format!("无法获取行情，已保留原设置：{error}"))?;
        let mut updates = HashMap::new();
        for (stock, result) in config.stocks.iter().zip(results) {
            let update = result.map_err(|error| {
                format!("无法获取 {} 的行情，已保留原设置：{error}", stock.symbol)
            })?;
            updates.insert(stock.symbol.trim().to_owned(), update);
        }
        Some(updates)
    } else {
        None
    };

    rebind_quick_view_shortcut(&app, &stored_config, &config).await?;
    if let Err(error) = save_config(&state.config_path, &config) {
        // 落盘失败时把系统级快捷键也恢复，避免内存、磁盘、实际行为三套状态打架。
        let _ = rebind_quick_view_shortcut(&app, &config, &stored_config).await;
        return Err(error.to_string());
    }
    *state
        .config
        .write()
        .map_err(|_| "无法保存设置：内部状态已损坏".to_owned())? = config.clone();
    state.refresh_schedule_changed.notify_one();

    match prefetched {
        Some(updates) => {
            *state
                .quotes
                .write()
                .map_err(|_| "无法保存设置：行情状态已损坏".to_owned())? = updates;
            *state
                .transport
                .write()
                .map_err(|_| "无法保存设置：连接状态已损坏".to_owned())? = ConnectionState::Live;
            state.record_refresh_success();
            update_tray(&app)?;
        }
        None if quote_identity_changed => {
            state
                .quotes
                .write()
                .map_err(|_| "无法保存设置：行情状态已损坏".to_owned())?
                .clear();
            *state
                .transport
                .write()
                .map_err(|_| "无法保存设置：连接状态已损坏".to_owned())? =
                ConnectionState::Connecting;
            update_tray(&app)?;
        }
        None => {}
    }

    let autostart_result = configure_launch_at_login(&app, config.launch_at_login);
    // 已预取过全部行情就不必再刷新；其余情况刷新一次让新配置立即生效。
    let refresh_result = if quote_identity_changed && config.provider == ProviderKind::Tencent {
        Ok(())
    } else {
        refresh_once(&app).await
    };

    if let Err(error) = autostart_result {
        return Err(format!("设置已保存，但登录启动更新失败：{error}"));
    }
    refresh_result.map_err(|error| format!("设置已保存，但行情刷新失败：{error}"))?;

    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AccentColor, ColorMode};

    #[test]
    fn appearance_only_saves_can_skip_unrelated_runtime_updates() {
        let saved = AppConfig::default();
        let mut draft = saved.clone();
        assert!(!only_appearance_changed(&saved, &draft));

        draft.appearance.mode = ColorMode::Light;
        draft.appearance.accent = AccentColor::Ocean;
        assert!(only_appearance_changed(&saved, &draft));

        draft.stocks[0].short_name = "新名称".into();
        assert!(!only_appearance_changed(&saved, &draft));
    }
}
