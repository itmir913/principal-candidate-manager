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
          style="width: 56px; height: 56px; background: var(--color-brand-soft);"
        >
          <svg width="28" height="28" viewBox="0 0 24 24" fill="none" style="stroke: var(--color-brand)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <path d="M22 10v6M2 10l10-5 10 5-10 5z"/>
            <path d="M6 12v5c3 3 9 3 12 0v-5"/>
          </svg>
        </div>
        <h1 class="text-2xl font-bold" style="color: var(--color-ink); margin: 0 0 6px;">{{ appInfo.title }}</h1>
        <p v-if="appInfo.desc" class="text-base" style="color: var(--color-ink-muted); margin: 0;">{{ appInfo.desc }}</p>
      </div>

      <!-- 1단계: 이용 안내 동의 -->
      <template v-if="!agreed">
        <div
          class="rounded-xl text-base leading-relaxed mb-6"
          style="padding: 20px 22px; background: var(--color-surface-sunken); border: 1px solid var(--color-line); color: var(--color-ink-strong); line-height: 1.9;"
        >
          <p class="font-semibold mb-3" style="color: var(--color-ink);">프로그램 이용 안내</p>
          <p class="mb-3">
            본 프로그램은 학교장추천전형 선발 업무를 편리하게 지원하기 위한 <strong>보조 도구</strong>입니다.
          </p>
          <p class="mb-3">
            프로그램은 입력된 자료를 바탕으로 점수를 계산하고 결과를 정리해 드리지만,
            최종 선발 결과의 정확성 확인 및 공식 결정은 <strong>담당자의 검토와 판단</strong>을 통해 이루어져야 합니다.
          </p>
          <p>
            이 프로그램의 사용으로 인해 발생할 수 있는 결과에 대한 책임은 프로그램 개발자에게 있지 않으며,
            운용 및 결과 활용에 관한 책임은 <strong>사용 기관에 있음</strong>을 확인하여 주시기 바랍니다.
          </p>
        </div>

        <div
          class="rounded-xl text-base leading-relaxed mb-4"
          style="padding: 16px 20px; background: var(--color-caution-soft); border: 1px solid var(--color-caution-line); color: var(--color-caution-deep);"
        >
          <p class="font-semibold mb-1.5" style="color: var(--color-caution-ink);">라이선스 안내</p>
          <p>
            본 프로그램은 <strong>PolyForm Noncommercial 1.0.0</strong> 라이선스에 따라
            학교·교육청 등 <strong>비상업적 목적에 한해</strong> 무료로 사용할 수 있습니다.
            학원·유료 입시 컨설팅 등 영리 목적의 사교육 기관에서의 사용은 엄격히 금지됩니다.
          </p>
        </div>

        <label class="flex items-start gap-3 cursor-pointer mb-4">
          <input
            v-model="checked"
            type="checkbox"
            class="mt-1 shrink-0"
            style="width: 18px; height: 18px; accent-color: var(--color-brand); cursor: pointer;"
          />
          <span class="text-base" style="color: var(--color-ink-strong);">위 내용을 확인하였으며, 이에 동의합니다.</span>
        </label>

        <button
          @click="agreed = true"
          :disabled="!checked"
          class="w-full text-base font-semibold disabled:opacity-40 transition-colors"
          style="padding: 12px; border: none; border-radius: 10px; background: var(--color-brand); color: var(--color-ink-invert); cursor: pointer;"
        >
          동의하고 계속하기
        </button>
      </template>

      <!-- 2단계: 비밀번호 설정 -->
      <template v-else>
        <div
          class="rounded-xl text-base leading-relaxed mb-6"
          style="padding: 14px 16px; background: var(--color-brand-soft); border: 1px solid var(--color-brand-line); color: var(--color-brand-strong);"
        >
          처음 실행되었습니다.<br>
          관리자 비밀번호를 설정하면 시스템이 시작됩니다.
        </div>

        <form @submit.prevent="handleSetup" class="flex flex-col gap-4">
          <div>
            <label class="block text-base font-medium mb-1.5" style="color: var(--color-ink-faint);">새 비밀번호</label>
            <input
              v-model="password"
              type="password"
              autocomplete="new-password"
              required
              minlength="8"
              placeholder="8자 이상"
              class="w-full text-base focus:outline-none focus:ring-2 focus:ring-blue-400"
              style="border: 1px solid var(--color-line); border-radius: 8px; padding: 10px 14px; box-sizing: border-box;"
            />
          </div>
          <div>
            <label class="block text-base font-medium mb-1.5" style="color: var(--color-ink-faint);">비밀번호 확인</label>
            <input
              v-model="confirm"
              type="password"
              autocomplete="new-password"
              required
              placeholder="동일한 비밀번호 입력"
              class="w-full text-base focus:outline-none focus:ring-2"
              :class="confirm && password !== confirm ? 'focus:ring-red-400' : 'focus:ring-blue-400'"
              :style="{
                border: confirm && password !== confirm ? '1px solid var(--color-danger-line-strong)' : '1px solid var(--color-line)',
                borderRadius: '8px', padding: '10px 14px', boxSizing: 'border-box',
              }"
            />
            <p v-if="confirm && password !== confirm" class="text-base mt-1.5" style="color: var(--color-danger);">
              비밀번호가 일치하지 않습니다.
            </p>
          </div>

          <button
            type="submit"
            :disabled="loading || !canSubmit"
            class="w-full text-base font-semibold disabled:opacity-40 transition-colors"
            style="padding: 12px; border: none; border-radius: 10px; background: var(--color-brand); color: var(--color-ink-invert); cursor: pointer; margin-top: 4px;"
          >{{ loading ? '설정 중…' : '시작하기' }}</button>
        </form>

        <p v-if="error" class="text-base text-center mt-4" style="color: var(--color-danger);">{{ error }}</p>
      </template>
    </div>
  </div>
</template>

<script setup>
import { ref, computed } from 'vue'
import { useRouter } from 'vue-router'
import { useAuthStore } from '../stores/auth'
import { useAppInfoStore } from '../stores/appInfo'

const router = useRouter()
const auth = useAuthStore()
const appInfo = useAppInfoStore()

const agreed = ref(false)
const checked = ref(false)
const password = ref('')
const confirm = ref('')
const loading = ref(false)
const error = ref(null)

const canSubmit = computed(
  () => password.value.length >= 8 && password.value === confirm.value
)

async function handleSetup() {
  if (!canSubmit.value) return
  error.value = null
  loading.value = true
  try {
    await auth.loginAdmin(password.value)  // 미초기화 상태 → 비밀번호 등록 + 토큰 발급
    router.push('/admin')
  } catch (e) {
    error.value = e.response?.data || '설정에 실패했습니다. 다시 시도해주세요.'
  } finally {
    loading.value = false
  }
}
</script>
