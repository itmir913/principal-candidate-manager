<template>
  <div
    class="fixed inset-0 flex items-center justify-center z-50"
    style="background: var(--color-scrim);"
    @keydown.escape.window="$emit('close')"
  >
    <div
      class="bg-surface flex flex-col"
      style="border-radius: 14px; box-shadow: var(--shadow-popover); width: 85vw; max-width: 85vw; height: 85vh; max-height: 85vh; margin: 0;"
    >
      <!-- 헤더 -->
      <div
        class="flex items-center justify-between flex-shrink-0"
        style="padding: 18px 22px; border-bottom: 1px solid var(--color-line-soft);"
      >
        <div>
          <h3 class="text-lg font-semibold" style="color: var(--color-ink); margin: 0;">
            {{ studentName }} — {{ app.univ_name }} {{ app.track_name }}
          </h3>
        </div>
        <button
          class="text-xl leading-none"
          style="background: none; border: none; cursor: pointer; color: var(--color-ink-muted);"
          @click="$emit('close')"
        >✕</button>
      </div>

      <!-- 본문 -->
      <div class="overflow-y-auto flex-1" style="padding: 18px 22px;">

        <!-- 기본 정보 -->
        <div class="rounded-xl mb-5" style="background: var(--color-surface-sunken); padding: 14px 16px; border: 1px solid var(--color-line);">
          <div class="grid grid-cols-1 gap-2" style="grid-template-columns: auto 1fr;">
            <span class="text-base font-medium" style="color: var(--color-ink-faint);">대학</span>
            <span class="text-base" style="color: var(--color-ink);">{{ app.univ_name }}</span>
            <span class="text-base font-medium" style="color: var(--color-ink-faint);">모집단위</span>
            <span class="text-base" style="color: var(--color-ink);">{{ app.track_name }}</span>
            <span class="text-base font-medium" style="color: var(--color-ink-faint);">학과명</span>
            <span class="text-base" style="color: var(--color-ink);">{{ app.department_name || '—' }}</span>
          </div>
        </div>

        <!-- 전형요소 표 -->
        <div v-if="loading" class="text-base text-center" style="color: var(--color-ink-muted); padding: 2rem 0;">
          로딩 중...
        </div>

        <div
          v-else-if="loadError"
          class="rounded-xl text-base text-center"
          style="background: var(--color-danger-soft); border: 1px solid var(--color-danger-line-strong); color: var(--color-danger-ink); padding: 1.5rem 1rem;"
        >
          전형요소를 불러오지 못했습니다: {{ loadError }}
        </div>

        <template v-else-if="areaContext.length > 0">
          <p class="text-base font-semibold mb-3" style="color: var(--color-ink-soft); text-transform: uppercase; letter-spacing: 0.05em;">
            전형요소
          </p>
          <div class="rounded-xl overflow-hidden" style="border: 1px solid var(--color-line);">
            <table class="w-full" style="border-collapse: collapse;">
              <thead>
                <tr style="background: var(--color-surface-sunken); border-bottom: 1px solid var(--color-line);">
                  <th class="text-base font-semibold text-left" style="padding: 10px 14px; color: var(--color-ink-soft);">전형요소명</th>
                  <th class="text-base font-semibold text-left" style="padding: 10px 14px; color: var(--color-ink-soft);">유형</th>
                  <th class="text-base font-semibold text-left" style="padding: 10px 14px; color: var(--color-ink-soft);">입력값</th>
                  <th class="text-base font-semibold text-right" style="padding: 10px 14px; color: var(--color-ink-soft); white-space: nowrap;">예상 점수</th>
                </tr>
              </thead>
              <tbody>
                <tr
                  v-for="area in areaContext"
                  :key="area.area_id"
                  style="border-bottom: 1px solid var(--color-line-soft);"
                >
                  <td class="text-base" style="padding: 10px 14px; color: var(--color-ink);">
                    <div class="flex items-center gap-2">
                      <span>{{ area.area_name }}</span>
                      <span
                        v-if="!area.editable"
                        class="text-base flex-shrink-0"
                        style="padding: 2px 7px; border-radius: 6px; background: var(--color-caution-soft); color: var(--color-caution-ink);"
                      >관리자 입력 고정</span>
                    </div>
                  </td>
                  <td class="text-base" style="padding: 10px 14px;">
                    <span style="padding: 2px 8px; border-radius: 6px; background: var(--color-surface-muted); color: var(--color-ink-faint);">{{ area.calc_type }}</span>
                  </td>
                  <td class="text-base" style="padding: 10px 14px;">
                    <span
                      v-if="area.current_values.length > 0"
                      style="color: var(--color-ink);"
                    >
                      <!-- MANUAL은 입력값이 곧 점수 — 단위 '점'을 프로그램이 강제 표시 -->
                      <template v-if="area.calc_type === 'MANUAL'">{{ area.current_values.join(', ') }} 점</template>
                      <template v-else-if="area.calc_type === 'NUMERIC' && area.unit">{{ area.current_values.join(', ') }} {{ area.unit }}</template>
                      <template v-else>{{ area.current_values.join(', ') }}</template>
                    </span>
                    <span v-else style="color: var(--color-danger);">데이터 없음</span>
                  </td>
                  <td class="text-base text-right" style="padding: 10px 14px; white-space: nowrap;">
                    <span v-if="scorePreviews[area.area_id] === undefined" style="color: var(--color-ink-muted);">—</span>
                    <span v-else-if="scorePreviews[area.area_id]?.error" class="text-base" style="color: var(--color-danger);">
                      {{ scorePreviews[area.area_id].error }}
                    </span>
                    <span
                      v-else-if="scorePreviews[area.area_id]?.score !== null && scorePreviews[area.area_id]?.score !== undefined"
                      style="color: var(--color-brand); font-weight: 500;"
                    >{{ formatScore(scorePreviews[area.area_id].score) }}점<span
                      v-if="scorePreviews[area.area_id].warning"
                      class="text-base"
                      style="display: block; white-space: normal; color: var(--color-caution);"
                    >⚠ {{ scorePreviews[area.area_id].warning }}</span></span>
                    <span v-else style="color: var(--color-ink-muted);">—</span>
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        </template>
      </div>

      <!-- 버튼 영역 -->
      <div
        class="flex items-center justify-end gap-3 flex-shrink-0"
        style="padding: 14px 22px; border-top: 1px solid var(--color-line-soft);"
      >
        <button
          class="text-base"
          style="padding: 9px 20px; border: 1px solid var(--color-line); background: var(--color-surface); color: var(--color-ink-soft); border-radius: 8px; cursor: pointer;"
          @click="$emit('close')"
        >닫기</button>
        <button
          class="text-base font-medium"
          style="padding: 9px 20px; border: 1px solid var(--color-danger-line-strong); background: var(--color-surface); color: var(--color-danger); border-radius: 8px; cursor: pointer;"
          :disabled="deleting"
          @click="onDelete"
        >{{ deleting ? '취소 중...' : '지원 취소' }}</button>
        <button
          class="text-base font-semibold"
          style="padding: 9px 22px; border: none; background: var(--color-brand); color: var(--color-ink-invert); border-radius: 8px; cursor: pointer;"
          @click="onEdit"
        >수정</button>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, onMounted } from 'vue'
import { dialog } from '../common/dialog.js'
import { teacherGetAreaContext, teacherAreaScorePreview, teacherDeleteApplication } from '../../api/teacher.js'
import { formatScore } from '../../utils/scorePreviewShared.js'

const props = defineProps({
  app: { type: Object, required: true },
  studentName: { type: String, required: true },
})
const emit = defineEmits(['close', 'edit', 'deleted'])

const loading   = ref(true)
const deleting  = ref(false)
const loadError = ref('')
const areaContext   = ref([])
const scorePreviews = ref({})

onMounted(async () => {
  try {
    const ctx = await teacherGetAreaContext(props.app.student_id, props.app.track_id)
    areaContext.value = ctx

    for (const area of ctx) {
      const vals = area.current_values.filter(v => v !== '')
      if (vals.length > 0) {
        try {
          const result = await teacherAreaScorePreview(area.area_id, props.app.track_id, vals)
          scorePreviews.value = { ...scorePreviews.value, [area.area_id]: result }
        } catch (e) {
          scorePreviews.value = {
            ...scorePreviews.value,
            [area.area_id]: { score: null, error: `계산 실패: ${e.response?.data || e.message}` },
          }
        }
      }
    }
  } catch (e) {
    // 전형요소 조회 실패를 "전형요소 없음" 빈 표로 위장하지 않는다
    areaContext.value = []
    loadError.value = e.response?.data ?? e.message ?? '오류가 발생했습니다'
  } finally {
    loading.value = false
  }
})

async function onDelete() {
  const confirmed = await dialog.confirm({
    title: '지원 취소',
    message: `${props.app.univ_name} ${props.app.track_name} 지원을 취소하시겠습니까?\n라운드가 진행 중인 동안에는 다시 등록할 수 있습니다.`,
    confirmText: '지원 취소',
    level: 'warn',
  })
  if (!confirmed) return

  deleting.value = true
  try {
    await teacherDeleteApplication(props.app.student_id, props.app.track_id, props.app.round_id)
    emit('deleted')
  } catch (e) {
    await dialog.alert({ title: '오류', message: e.response?.data || e.message, level: 'error' })
  } finally {
    deleting.value = false
  }
}

function onEdit() {
  emit('edit', props.app)
  emit('close')
}
</script>
