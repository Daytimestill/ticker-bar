<script setup lang="ts">
import { accentPresets, colorModes, type AppearanceConfig } from '../settings'

const appearance = defineModel<AppearanceConfig>({ required: true })
defineProps<{ disabled: boolean }>()

function selectMode(mode: AppearanceConfig['mode']) {
  appearance.value = { ...appearance.value, mode }
}

function selectAccent(accent: AppearanceConfig['accent']) {
  appearance.value = { ...appearance.value, accent }
}
</script>

<template>
  <section class="settings-page appearance-page" aria-label="外观偏好">
    <fieldset class="appearance-group" :disabled="disabled" aria-describedby="appearance-mode-hint">
      <legend>界面模式</legend>
      <p id="appearance-mode-hint">选择背景和文字明暗，预览会立即更新。</p>
      <div class="appearance-modes">
        <label v-for="mode in colorModes" :key="mode.value" class="appearance-choice">
          <input
            type="radio"
            class="sr-only"
            name="color-mode"
            :value="mode.value"
            :checked="appearance.mode === mode.value"
            @change="selectMode(mode.value)"
          />
          <span class="mode-tile">
            <span class="mode-sample" :data-theme="mode.value" aria-hidden="true">
              <span class="sample-rail">
                <i
                  v-for="mark in 3"
                  :key="mark"
                  :class="{ 'sample-rail-active': mark === 1 }"
                ></i>
              </span>
              <span class="sample-content">
                <span class="sample-heading">行情速览</span>
                <span class="sample-quote"><b>42.85</b><small>↑1.42%</small></span>
                <span class="sample-line"></span>
              </span>
            </span>
            <span class="mode-caption">
              <span>{{ mode.label }}</span>
              <span class="choice-indicator" aria-hidden="true">
                <svg viewBox="0 0 16 16"><path d="m4.5 8 2.4 2.4 4.6-4.8" /></svg>
              </span>
            </span>
          </span>
        </label>
      </div>
    </fieldset>

    <fieldset class="appearance-group" :disabled="disabled" aria-describedby="appearance-accent-hint">
      <legend>主题色</legend>
      <p id="appearance-accent-hint">用于按钮、选中项和焦点提示，不改变行情的涨跌颜色。</p>
      <div class="appearance-accents">
        <label v-for="preset in accentPresets" :key="preset.value" class="appearance-choice">
          <input
            type="radio"
            class="sr-only"
            name="accent-color"
            :value="preset.value"
            :checked="appearance.accent === preset.value"
            @change="selectAccent(preset.value)"
          />
          <span class="accent-tile">
            <span class="accent-chip" :data-preset="preset.value" aria-hidden="true">
              <svg viewBox="0 0 16 16"><path d="m4.5 8 2.4 2.4 4.6-4.8" /></svg>
            </span>
            {{ preset.label }}
          </span>
        </label>
      </div>
    </fieldset>

    <p class="appearance-note">
      <svg viewBox="0 0 20 20" aria-hidden="true">
        <circle cx="10" cy="10" r="7" /><path d="M10 9.5v4m0-7v.1" />
      </svg>
      保存后同步到快捷速览。macOS 菜单栏和系统菜单仍使用系统外观。
    </p>
  </section>
</template>

<style scoped>
.appearance-page {
  inline-size: 100%;
  max-inline-size: 680px;
  margin-block-start: 9px;
}

.appearance-group {
  min-inline-size: 0;
  border: 0;
  padding: 0;
  margin: 0;
}

.appearance-group + .appearance-group {
  margin-block-start: 28px;
}

.appearance-group legend {
  padding: 0;
  color: var(--text);
  font-size: 15px;
  font-weight: 650;
}

.appearance-group p {
  margin: 5px 0 13px;
  color: var(--text-secondary);
  font-size: var(--font-small);
  line-height: 1.55;
}

.appearance-modes,
.appearance-accents {
  display: grid;
  gap: 10px;
}

.appearance-modes {
  grid-template-columns: repeat(2, minmax(0, 1fr));
}

.appearance-accents {
  grid-template-columns: repeat(auto-fit, minmax(112px, 1fr));
}

.appearance-choice {
  position: relative;
  min-inline-size: 0;
  cursor: pointer;
}

.appearance-group:disabled .appearance-choice {
  cursor: wait;
}

.mode-tile,
.accent-tile {
  margin: 0;
  border: 1px solid var(--line-strong);
  border-radius: 10px;
  color: var(--text);
  background: var(--surface);
}

.mode-tile {
  display: grid;
  padding: 8px;
}

.accent-tile {
  display: flex;
  min-block-size: 46px;
  align-items: center;
  gap: 9px;
  padding: 7px 11px;
  white-space: nowrap;
}

.appearance-choice:hover > :is(.mode-tile, .accent-tile) {
  background: var(--surface-hover);
}

.appearance-choice > input:checked + :is(.mode-tile, .accent-tile) {
  border-color: var(--accent);
  background: var(--accent-soft);
}

.appearance-choice > input:focus-visible + :is(.mode-tile, .accent-tile) {
  outline: 2px solid var(--accent);
  outline-offset: 3px;
}

.mode-sample {
  display: grid;
  grid-template-columns: 46px minmax(0, 1fr);
  min-block-size: 86px;
  overflow: hidden;
  border: 1px solid var(--line);
  border-radius: 6px;
  background: var(--canvas);
}

.sample-rail {
  display: grid;
  align-content: start;
  gap: 6px;
  border-inline-end: 1px solid var(--line);
  padding: 12px 8px;
  background: var(--sidebar);
}

.sample-rail i {
  display: block;
  block-size: 9px;
  border-radius: 3px;
  background: var(--surface-hover);
}

.sample-rail .sample-rail-active {
  border-inline-start: 2px solid var(--accent);
  background: var(--accent-soft);
}

.sample-content {
  display: grid;
  align-content: center;
  justify-items: start;
  gap: 6px;
  padding: 9px clamp(8px, 2vw, 20px);
}

.sample-heading {
  color: var(--text-secondary);
  font-size: 11px;
}

.sample-quote {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  column-gap: 9px;
  color: var(--text);
  font-variant-numeric: tabular-nums;
}

.sample-quote b {
  font-size: 19px;
  font-weight: 670;
  line-height: 1.1;
}

.sample-quote small {
  color: var(--gain);
  font-size: 11px;
}

.sample-line {
  inline-size: min(74px, 72%);
  block-size: 3px;
  border-radius: 2px;
  background: var(--line-strong);
}

.mode-caption {
  display: flex;
  min-block-size: 31px;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 4px 4px 0;
  font-size: var(--font-body);
  font-weight: 600;
}

.choice-indicator,
.accent-chip {
  display: grid;
  inline-size: 18px;
  block-size: 18px;
  flex: 0 0 auto;
  place-items: center;
  border-radius: 50%;
}

.choice-indicator {
  border: 1px solid var(--control-boundary);
}

.accent-chip {
  inline-size: 22px;
  block-size: 22px;
  background: var(--accent-fill);
}

.choice-indicator svg,
.accent-chip svg,
.appearance-note svg {
  inline-size: 15px;
  block-size: 15px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.65;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.choice-indicator svg,
.accent-chip svg {
  visibility: hidden;
  color: white;
}

.appearance-choice > input:checked + .mode-tile .choice-indicator {
  border-color: transparent;
  background: var(--accent-fill);
}

.appearance-choice > input:checked + span svg {
  visibility: visible;
}

.appearance-note {
  display: flex;
  align-items: flex-start;
  gap: 7px;
  margin: 24px 0 0;
  border-top: 1px solid var(--line);
  padding-top: 12px;
  color: var(--text-secondary);
  font-size: var(--font-small);
  line-height: 1.55;
}

.appearance-note svg {
  flex: 0 0 auto;
  margin-top: 2px;
}

@media (forced-colors: active) {
  .appearance-choice > input:checked + :is(.mode-tile, .accent-tile) {
    border-color: Highlight;
    outline: 1px solid Highlight;
  }
}
</style>
