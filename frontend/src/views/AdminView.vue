<template>
  <div class="flex h-screen overflow-hidden" style="background: var(--color-canvas);">

    <!-- 사이드바 -->
    <aside
      class="flex flex-col flex-shrink-0 bg-surface overflow-hidden"
      :style="{
        width: collapsed ? '64px' : '240px',
        borderRight: '1px solid var(--color-line-stone)',
        transition: 'width 0.2s ease',
      }"
    >
      <!-- 로고 + 접기 버튼 -->
      <div
        class="flex items-center flex-shrink-0"
        :style="{
          height: '60px',
          borderBottom: '1px solid var(--color-line-soft)',
          justifyContent: collapsed ? 'center' : 'space-between',
          padding: collapsed ? '0' : '0 14px 0 16px',
        }"
      >
        <!-- min-w-0 + truncate: 제목이 길어도 접기 버튼을 밀어내지 않는다.
             학교 이름을 넣으면 기본 문구보다 훨씬 길어져 버튼이 사이드바 밖으로 나갔다.
             잘린 제목은 title 속성으로 전체를 볼 수 있게 한다. -->
        <div v-if="!collapsed" class="flex items-center gap-2 min-w-0 flex-1">
          <svg class="flex-shrink-0" width="20" height="20" viewBox="0 0 24 24" fill="none" style="stroke: var(--color-brand)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <path d="M22 10v6M2 10l10-5 10 5-10 5z"/>
            <path d="M6 12v5c3 3 9 3 12 0v-5"/>
          </svg>
          <span
            class="text-base font-bold truncate"
            style="color: var(--color-ink);"
            :title="appInfo.sidebarTitle"
          >{{ appInfo.sidebarTitle }}</span>
        </div>
        <button
          @click="collapsed = !collapsed"
          class="flex items-center justify-center p-1.5 rounded-md flex-shrink-0"
          style="background: none; border: none; cursor: pointer; color: var(--color-ink-muted);"
        >
          <ChevronRight v-if="collapsed" :size="18" />
          <Menu v-else :size="18" />
        </button>
      </div>

      <!-- 메뉴 내비게이션 -->
      <nav class="flex-1 overflow-y-auto" style="padding: 10px 8px; display: flex; flex-direction: column; gap: 2px;">
        <!-- 주 메뉴 -->
        <button
          v-for="item in mainMenus"
          :key="item.key"
          @click="active = item.key"
          :title="item.label"
          class="w-full rounded-lg text-base transition-all duration-150"
          :style="{
            display: 'flex',
            alignItems: 'center',
            gap: collapsed ? '0' : '12px',
            justifyContent: collapsed ? 'center' : 'flex-start',
            padding: collapsed ? '10px 0' : '10px 14px',
            border: 'none',
            cursor: 'pointer',
            fontWeight: active === item.key ? '600' : '400',
            color: active === item.key ? 'var(--color-brand-strong)' : 'var(--color-ink-faint)',
            background: active === item.key ? 'var(--color-brand-soft)' : 'transparent',
          }"
        >
          <span class="relative flex-shrink-0 flex">
            <component :is="item.icon" :size="20" />
          </span>
          <span v-if="!collapsed" class="whitespace-nowrap">{{ item.label }}</span>
        </button>

        <div style="margin: 8px 0; border-top: 1px solid var(--color-line-soft);" />

        <!-- 하단 서브 메뉴 -->
        <button
          v-for="item in subMenus"
          :key="item.key"
          @click="active = item.key"
          :title="item.label"
          class="w-full rounded-lg text-base transition-all duration-150"
          :style="{
            display: 'flex',
            alignItems: 'center',
            gap: collapsed ? '0' : '12px',
            justifyContent: collapsed ? 'center' : 'flex-start',
            padding: collapsed ? '10px 0' : '10px 14px',
            border: 'none',
            cursor: 'pointer',
            fontWeight: active === item.key ? '600' : '400',
            color: active === item.key ? 'var(--color-brand-strong)' : 'var(--color-ink-faint)',
            background: active === item.key ? 'var(--color-brand-soft)' : 'transparent',
          }"
        >
          <span class="relative flex-shrink-0 flex">
            <component :is="item.icon" :size="20" />
            <span
              v-if="item.badge"
              class="absolute rounded-full"
              style="top: -3px; right: -3px; width: 7px; height: 7px; background: var(--color-danger); border: 1.5px solid var(--color-line-invert);"
            />
          </span>
          <template v-if="!collapsed">
            <span class="whitespace-nowrap">{{ item.label }}</span>
            <span
              v-if="item.badge"
              class="ml-auto text-xs font-bold"
              style="color: var(--color-danger-strong); background: var(--color-danger-tint); padding: 2px 8px; border-radius: 999px;"
            >NEW</span><!-- 이 곳에서만 text-xs 허용함 -->
          </template>
        </button>
      </nav>

      <!-- 하단 사용자 카드 -->
      <div :style="{ padding: collapsed ? '10px 8px' : '10px', flexShrink: 0, borderTop: '1px solid var(--color-line-warm)' }">
        <!-- 접힘: 아바타 -->
        <div v-if="collapsed" class="flex justify-center items-center" style="padding: 6px 0;">
          <div
            class="flex items-center justify-center rounded-full font-bold"
            style="width: 36px; height: 36px; background: var(--color-brand-tint); color: var(--color-brand-strong); font-size: 16px;"
          >관</div>
        </div>
        <!-- 펼침: 정보 카드 -->
        <div
          v-else
          style="background: var(--color-surface-warm); border-radius: 10px; padding: 12px 14px; display: flex; flex-direction: column; gap: 10px;"
        >
          <!-- 라운드 상태 -->
          <div class="flex items-center gap-2 pb-2" style="border-bottom: 1px solid var(--color-line-warm);">
            <div
              class="rounded-full flex-shrink-0"
              :style="{ width: '8px', height: '8px', background: roundLoadError ? 'var(--color-danger)' : currentRound ? 'var(--color-success-mid)' : 'var(--color-control-busy)' }"
            />
            <span
              class="text-base font-medium whitespace-nowrap"
              :style="{ color: roundLoadError ? 'var(--color-danger-deep)' : currentRound ? 'var(--color-success-strong)' : 'var(--color-ink-faint)' }"
              :title="roundLoadError || undefined"
            >
              {{ roundLoadError ? '라운드 확인 실패' : currentRound ? `${currentRound.id}차 라운드 진행 중` : '진행 중인 라운드 없음' }}
            </span>
          </div>
          <!-- 사용자 정보 -->
          <div>
            <p class="text-base font-semibold whitespace-nowrap" style="margin: 0; color: var(--color-ink);">관리자</p>
            <p class="text-base whitespace-nowrap" style="margin: 2px 0 0; color: var(--color-ink-muted);">시스템 관리자</p>
          </div>
          <!-- 액션 버튼 -->
          <div class="flex gap-3">
            <button
              @click="showPwModal = true"
              class="flex items-center gap-1 text-base"
              style="background: none; border: none; cursor: pointer; color: var(--color-ink-muted); padding: 0;"
            >
              <KeyRound :size="14" /> 비번변경
            </button>
            <button
              @click="logout"
              class="flex items-center gap-1 text-base"
              style="background: none; border: none; cursor: pointer; color: var(--color-ink-muted); padding: 0;"
            >
              <LogOut :size="14" /> 로그아웃
            </button>
          </div>
        </div>
      </div>
    </aside>

    <!-- 메인 콘텐츠 -->
    <main
        class="flex-1 overflow-y-auto"
        style="scrollbar-gutter: stable;"
    >
      <!-- 탭 전환 페이드. key를 active로 잡아야 탭이 바뀔 때 트랜지션이 걸린다 -->
      <Transition name="tab-fade" mode="out-in">
        <div :key="active">
          <Suspense v-if="currentTab">
            <component :is="currentTab" />
          </Suspense>
          <div v-else class="flex items-center justify-center" style="height: 320px;">
            <p class="text-base" style="color: var(--color-ink-muted);">{{ currentMenuItem?.label ?? '' }} 탭 준비 중</p>
          </div>
        </div>
      </Transition>
    </main>

    <!-- 비밀번호 변경 모달 -->
    <div v-if="showPwModal" class="fixed inset-0 flex items-center justify-center z-50" style="background: var(--color-scrim);">
      <div class="bg-surface" style="border-radius: 14px; box-shadow: var(--shadow-popover); padding: 1.75rem; width: 340px;">
        <h2 class="text-lg font-semibold mb-5" style="color: var(--color-ink);">관리자 비밀번호 변경</h2>
        <div class="space-y-4 mb-5">
          <div>
            <label class="block text-base font-medium mb-1.5" style="color: var(--color-ink-faint);">현재 비밀번호</label>
            <input
              v-model="currentPw"
              type="password"
              autocomplete="current-password"
              class="w-full text-base focus:outline-none focus:ring-2 focus:ring-blue-400"
              style="border: 1px solid var(--color-line); border-radius: 8px; padding: 10px 14px; box-sizing: border-box;"
            />
          </div>
          <div>
            <label class="block text-base font-medium mb-1.5" style="color: var(--color-ink-faint);">새 비밀번호</label>
            <input
              v-model="newPw"
              type="password"
              autocomplete="new-password"
              class="w-full text-base focus:outline-none focus:ring-2 focus:ring-blue-400"
              style="border: 1px solid var(--color-line); border-radius: 8px; padding: 10px 14px; box-sizing: border-box;"
            />
          </div>
          <div>
            <label class="block text-base font-medium mb-1.5" style="color: var(--color-ink-faint);">새 비밀번호 재입력</label>
            <input
              v-model="confirmPw"
              type="password"
              autocomplete="new-password"
              class="w-full text-base focus:outline-none focus:ring-2 focus:ring-blue-400"
              style="border: 1px solid var(--color-line); border-radius: 8px; padding: 10px 14px; box-sizing: border-box;"
              @keyup.enter="changePw"
            />
          </div>
        </div>
        <p v-if="pwError" class="text-base text-red-500 mb-3">{{ pwError }}</p>
        <div class="flex gap-2 justify-end">
          <button
            @click="closePwModal"
            class="text-base"
            style="padding: 10px 20px; border-radius: 8px; border: 1px solid var(--color-line); background: var(--color-surface); cursor: pointer; color: var(--color-ink-faint);"
          >취소</button>
          <button
            :disabled="!currentPw || !newPw || !confirmPw || pwLoading"
            @click="changePw"
            class="text-base font-semibold disabled:opacity-40"
            style="padding: 10px 20px; border-radius: 8px; border: none; background: var(--color-brand); cursor: pointer; color: var(--color-ink-invert);"
          >{{ pwLoading ? '변경 중...' : '변경' }}</button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, computed, defineAsyncComponent, onMounted, provide } from 'vue'
import axios from 'axios'
import { useRouter } from 'vue-router'
import { useAuthStore } from '../stores/auth.js'
import { useAppInfoStore } from '../stores/appInfo.js'

import { changeAdminPassword, getCurrentRound } from '../api/admin.js'
import { dialog } from '../components/common/dialog.js'
import {
  Home, Trophy, LayoutGrid, Users, SlidersHorizontal,
  Building2, BookOpen, RefreshCw, ChevronRight, LogOut, KeyRound, Menu, ScrollText, Settings,
} from 'lucide-vue-next'

const router = useRouter()
const auth = useAuthStore()
const appInfo = useAppInfoStore()

// ── 탭 컴포넌트 ──────────────────────────────────────────────
const OverviewTab = defineAsyncComponent(() => import('../components/admin/OverviewTab.vue'))
const RoundsTab   = defineAsyncComponent(() => import('../components/admin/RoundsTab.vue'))
const ClassesTab  = defineAsyncComponent(() => import('../components/admin/ClassesTab.vue'))
const StudentsTab = defineAsyncComponent(() => import('../components/admin/StudentsTab.vue'))
const AreasTab    = defineAsyncComponent(() => import('../components/admin/AreasTab.vue'))
const UnivTab     = defineAsyncComponent(() => import('../components/admin/UniversitiesTab.vue'))
const UpdateTab   = defineAsyncComponent(() => import('../components/admin/UpdateTab.vue'))
const ManualTab   = defineAsyncComponent(() => import('../components/admin/ManualTab.vue'))
const AuditTab    = defineAsyncComponent(() => import('../components/admin/AuditTab.vue'))
const SettingsTab = defineAsyncComponent(() => import('../components/admin/SettingsTab.vue'))

// ── 메뉴 정의 ────────────────────────────────────────────────
const mainMenus = [
  { key: 'home',     label: '개요',          icon: Home },
  { key: 'classes',  label: '학급 관리',     icon: LayoutGrid },
  { key: 'students', label: '학생 관리',     icon: Users },
  { key: 'areas',    label: '전형요소 설정', icon: SlidersHorizontal },
  { key: 'univs',    label: '대학 설정',     icon: Building2 },
  { key: 'rounds',   label: '라운드 관리',   icon: Trophy },
]

const hasUpdate = ref(false)

// 주 메뉴는 선발을 진행하는 순서(개요 → 학급·학생 → 전형요소·대학 → 라운드)다.
// 감사 기록은 그 흐름을 돌리는 화면이 아니라 지나간 일을 들춰 보는 화면이라 아래 묶음에 둔다.
const subMenus = computed(() => [
  { key: 'settings', label: '설정',    icon: Settings,  badge: false      },
  { key: 'manual',  label: '매뉴얼',   icon: BookOpen,  badge: false      },
  { key: 'audit',   label: '감사 기록', icon: ScrollText, badge: false     },
  { key: 'update',  label: '업데이트 & 백업', icon: RefreshCw, badge: hasUpdate.value },
])

const allMenus = computed(() => [...mainMenus, ...subMenus.value])

// ── 활성 탭 ──────────────────────────────────────────────────
const active = ref('home')

const currentTab = computed(() => {
  if (active.value === 'home')     return OverviewTab
  if (active.value === 'classes')  return ClassesTab
  if (active.value === 'students') return StudentsTab
  if (active.value === 'areas')    return AreasTab
  if (active.value === 'univs')    return UnivTab
  if (active.value === 'rounds')   return RoundsTab
  if (active.value === 'update')   return UpdateTab
  if (active.value === 'manual')   return ManualTab
  if (active.value === 'audit')    return AuditTab
  if (active.value === 'settings') return SettingsTab
  return null
})

const currentMenuItem = computed(() => allMenus.value.find(m => m.key === active.value))

// ── 사이드바 접기 ─────────────────────────────────────────────
const collapsed = ref(false)

// ── 현재 라운드 ───────────────────────────────────────────────
const currentRound = ref(null)
// 조회 실패를 사이드바의 "진행 중인 라운드 없음"으로 위장하지 않는다 —
// 실패면 "라운드 확인 실패"를 보이고 원인은 title 로 남긴다.
const roundLoadError = ref('')

async function refreshRound() {
  try {
    currentRound.value = await getCurrentRound()
    roundLoadError.value = ''
  } catch (e) {
    currentRound.value = null
    roundLoadError.value = String(e.response?.data || e.message || '오류')
  }
}

provide('refreshRound', refreshRound)
provide('setActiveTab', (key) => { active.value = key })

function stripV(v) {
  return (v ?? '').replace(/^v/i, '').trim()
}

onMounted(async () => {
  await refreshRound()

  // 업데이트 뱃지: 백그라운드에서 조용히 확인
  try {
    const [verRes, ghRes] = await Promise.all([
      axios.get('/api/version'),
      fetch('https://api.github.com/repos/itmir913/principal-candidate-manager/releases/latest', {
        headers: { Accept: 'application/vnd.github+json' },
      }),
    ])
    if (ghRes.ok) {
      const gh = await ghRes.json()
      hasUpdate.value = stripV(verRes.data.version) !== stripV(gh.tag_name)
    }
  } catch {
    // 업데이트 확인 실패 시 뱃지 표시 안 함
  }
})

// ── 비밀번호 변경 ─────────────────────────────────────────────
const showPwModal = ref(false)
const currentPw = ref('')
const newPw = ref('')
const confirmPw = ref('')
const pwError = ref('')
const pwLoading = ref(false)

function closePwModal() {
  showPwModal.value = false
  currentPw.value = ''
  newPw.value = ''
  confirmPw.value = ''
  pwError.value = ''
}

async function changePw() {
  if (!currentPw.value || !newPw.value || !confirmPw.value) return
  if (newPw.value.length < 8) {
    pwError.value = '새 비밀번호는 8자 이상이어야 합니다.'
    return
  }
  if (newPw.value !== confirmPw.value) {
    pwError.value = '새 비밀번호가 일치하지 않습니다.'
    return
  }
  pwLoading.value = true
  pwError.value = ''
  try {
    await changeAdminPassword(currentPw.value, newPw.value)
    closePwModal()
    await dialog.alert({ title: '완료', message: '비밀번호가 변경되었습니다.' })
  } catch (e) {
    pwError.value = e.response?.data || e.message
  } finally {
    pwLoading.value = false
  }
}

function logout() {
  auth.logout()
  router.push('/login')
}
</script>

<style scoped>
/* 탭 전환이 뚝 끊겨 보이지 않도록 아주 짧은 페이드만 준다.
   나가는 쪽을 더 짧게 잡아야 클릭 반응이 굼떠 보이지 않는다. */
.tab-fade-enter-active { transition: opacity 0.18s ease; }
.tab-fade-leave-active { transition: opacity 0.1s ease; }
.tab-fade-enter-from,
.tab-fade-leave-to { opacity: 0; }
</style>
