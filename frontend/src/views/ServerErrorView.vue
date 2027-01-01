<template>
  <div class="min-h-screen flex items-center justify-center p-6" style="background: var(--color-canvas);">
    <div
      class="w-full bg-surface"
      style="max-width: 840px; border-radius: 20px; box-shadow: var(--shadow-raised); padding: 2.5rem;"
    >
      <!-- 헤더 -->
      <div class="text-center mb-8">
        <div
          class="inline-flex items-center justify-center rounded-2xl mb-4"
          style="width: 56px; height: 56px; background: var(--color-danger-soft);"
        >
          <svg width="28" height="28" viewBox="0 0 24 24" fill="none" style="stroke: var(--color-danger-strong)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <circle cx="12" cy="12" r="10"/>
            <line x1="12" y1="8" x2="12" y2="12"/>
            <line x1="12" y1="16" x2="12.01" y2="16"/>
          </svg>
        </div>
        <h1 class="text-2xl font-bold" style="color: var(--color-ink); margin: 0 0 6px;">서버 시작 오류</h1>
        <p class="text-base" style="color: var(--color-ink-muted); margin: 0;">{{ appInfo.fullTitle }}</p>
      </div>

      <!-- 스키마 버전 불일치 -->
      <template v-if="code === 'SCHEMA_TOO_NEW'">
        <div
          class="rounded-xl text-base leading-relaxed mb-6"
          style="padding: 20px 22px; background: var(--color-orange-soft); border: 1px solid var(--color-orange-line); color: var(--color-orange-deep);"
        >
          <p class="font-semibold mb-3" style="color: var(--color-orange-ink);">버전 불일치 오류</p>
          <p class="mb-4">
            현재 데이터베이스는 <strong>더 높은 버전의 앱</strong>에서 생성된 것입니다.<br>
            이 앱으로는 해당 데이터베이스를 열 수 없습니다.
          </p>
          <div class="flex gap-6 text-base" style="color: var(--color-caution-ink);">
            <div
              class="flex-1 rounded-lg text-center"
              style="padding: 12px; background: var(--color-caution-tint); border: 1px solid var(--color-caution-line);"
            >
              <div class="font-semibold mb-1">현재 데이터베이스</div>
              <div class="text-2xl font-bold" style="color: var(--color-caution-strong);">v{{ dbVer }}</div>
            </div>
            <div class="flex items-center" style="color: var(--color-caution); font-size: 1.5rem;">→</div>
            <div
              class="flex-1 rounded-lg text-center"
              style="padding: 12px; background: var(--color-yellow-tint); border: 1px solid var(--color-yellow-line);"
            >
              <div class="font-semibold mb-1">이 앱 지원 버전</div>
              <div class="text-2xl font-bold" style="color: var(--color-caution-strong);">v{{ appVer }}</div>
            </div>
          </div>
        </div>

        <div
          class="rounded-xl text-base leading-relaxed mb-6"
          style="padding: 16px 20px; background: var(--color-brand-soft); border: 1px solid var(--color-brand-line); color: var(--color-brand-strong);"
        >
          <p class="font-semibold mb-1.5" style="color: var(--color-brand-deep);">해결 방법</p>
          <p>최신 버전의 앱을 다운로드하여 설치한 후 다시 접속해 주세요.</p>
        </div>
      </template>

      <!-- 일반 서버 오류 -->
      <template v-else>
        <div
          class="rounded-xl text-base leading-relaxed mb-6"
          style="padding: 20px 22px; background: var(--color-danger-soft); border: 1px solid var(--color-danger-line); color: var(--color-danger-max);"
        >
          <p class="font-semibold mb-3" style="color: var(--color-danger-ink);">서버 초기화 실패</p>
          <p class="mb-0" style="white-space: pre-wrap; word-break: break-all;">{{ message }}</p>
        </div>
      </template>

      <!-- 공통 안내 -->
      <div
        class="rounded-xl text-base"
        style="padding: 14px 18px; background: var(--color-surface-sunken); border: 1px solid var(--color-line); color: var(--color-ink-faint);"
      >
        서버를 실행 중인 컴퓨터의 담당자에게 문의하세요.
      </div>
    </div>
  </div>
</template>

<script setup>
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import { useAppInfoStore } from '../stores/appInfo'

const route = useRoute()
const appInfo = useAppInfoStore()

const code    = computed(() => route.query.code ?? 'SERVER_ERROR')
const message = computed(() => route.query.message ?? '알 수 없는 오류가 발생했습니다.')
const dbVer   = computed(() => route.query.db_ver)
const appVer  = computed(() => route.query.app_ver)
</script>
