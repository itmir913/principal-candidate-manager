<template>
  <!-- 전체 레이아웃: 세로 flex, 뷰포트 전체 높이 -->
  <div class="flex flex-col">

    <!-- 페이지 헤더 -->
    <div ref="pageTopRef" class="flex-shrink-0 pt-8 pb-5 px-4 sm:px-10 flex items-start justify-between gap-4 flex-wrap">
      <div>
        <p class="text-base mb-1" style="color: var(--color-ink-muted);">담임 교사</p>
        <h1 class="text-2xl font-semibold" style="color: var(--color-ink); margin: 0;">지원자 등록</h1>
      </div>

      <!-- 확정 영역 (OPEN 라운드 있을 때만) -->
      <div v-if="currentRound && loaded" class="flex items-center gap-3 flex-wrap mt-2">
        <!-- 미확정 -->
        <template v-if="!confirmation?.confirmed">
          <button
            class="text-base font-semibold rounded-lg disabled:opacity-40"
            style="padding: 9px 20px; border: none; background: var(--color-success); color: var(--color-ink-invert); cursor: pointer;"
            :disabled="confirmActing"
            @click="handleConfirm"
          >입력 완료 확정</button>
        </template>
        <!-- 확정됨 -->
        <template v-else>
          <span
            class="text-base font-semibold"
            style="padding: 7px 16px; border-radius: 8px; background: var(--color-success-soft); color: var(--color-success-strong); border: 1px solid var(--color-success-line);"
          >✓ 입력 확정됨</span>
          <span class="text-base" style="color: var(--color-ink-muted);">{{ fmtLocal(confirmation.confirmed_at) }}</span>
          <button
            class="text-base rounded-lg disabled:opacity-40"
            style="padding: 7px 14px; border: 1px solid var(--color-line); background: var(--color-surface); color: var(--color-ink-faint); cursor: pointer;"
            :disabled="confirmActing"
            @click="handleRevokeConfirmation"
          >확정 취소</button>
        </template>
      </div>
    </div>

    <!-- 여백은 카드가 갖는다. wrapper 에 두면 제목 미지정으로 카드가 숨었을 때
         빈 20px 만 남아 헤더와 도움말 사이가 벌어진다 (다른 탭과 같은 방식). -->
    <div class="px-4 sm:px-10">
      <ProductInfoCard class="mb-5" />
    </div>

    <div v-if="loaded && !loadError" class="px-4 sm:px-10 pb-5">
      <HelpBox
        :key="helpBox.key"
        :storage-key="helpBox.key"
        :title="helpBox.title"
        :intro="helpBox.intro"
        :items="helpBox.items"
      />
    </div>

    <!-- 로드 오류 — 서버 오류를 "라운드 없음" 빈 상태로 위장하지 않는다 -->
    <div v-if="loadError" class="px-4 sm:px-10 pb-8">
      <div
        class="rounded-xl flex items-center justify-center"
        style="background: var(--color-danger-soft); box-shadow: 0 0 0 1px var(--color-danger-line-strong); height: 240px;"
      >
        <p class="text-base" style="color: var(--color-danger-ink);">지원자 정보를 불러오지 못했습니다: {{ loadError }}</p>
      </div>
    </div>

    <!-- 진행 중 라운드 없음 — currentRound 접근 전에 차단 (렌더 오류 방지) -->
    <div v-else-if="!currentRound" class="px-4 sm:px-10 pb-8">
      <div
        class="rounded-xl flex items-center justify-center"
        style="background: var(--color-surface); box-shadow: var(--shadow-panel); height: 240px;"
      >
        <p class="text-base" style="color: var(--color-ink-muted);">진행 중인 라운드가 없습니다. 관리자가 라운드를 열면 지원자를 등록할 수 있습니다.</p>
      </div>
    </div>

    <!-- 두 열 레이아웃 (남은 높이 전체 차지) -->
    <div v-else class="flex flex-col lg:flex-row gap-6 px-4 sm:px-10 pb-8">

      <!-- ── 좌측: 학생 목록 ── -->
      <div
        class="flex flex-col w-full lg:flex-shrink-0 lg:w-[220px] lg:overflow-hidden rounded-xl"
        style="background: var(--color-surface); box-shadow: var(--shadow-panel);"
      >
        <div class="flex-shrink-0 text-base font-semibold" style="padding: 14px 16px; border-bottom: 1px solid var(--color-line); color: var(--color-ink-soft);">
          학생 목록 ({{ students.length }}명)
        </div>
        <div>
          <div
            v-for="s in students"
            :key="s.id"
            class="flex items-center justify-between cursor-pointer text-base"
            style="padding: 12px 16px; border-bottom: 1px solid var(--color-line-soft); border-left: 3px solid transparent; transition: background 0.1s;"
            :style="{
              background: selectedStudent?.id === s.id ? 'var(--color-brand-soft)' : 'transparent',
              borderLeftColor: selectedStudent?.id === s.id ? 'var(--color-brand)' : 'transparent',
            }"
            @click="selectStudent(s)"
          >
            <span class="font-medium" style="color: var(--color-ink);">
              <template v-if="auth.teacherKind === 'graduate'">{{ s.student_code }} {{ s.name }}</template>
              <template v-else>{{ s.seq_no }}번 {{ s.name }}</template>
            </span>
            <span
              v-if="getStudentAppCount(s.id) > 0"
              class="text-base font-semibold"
              style="color: var(--color-brand);"
            >{{ getStudentAppCount(s.id) }}</span>
          </div>
        </div>
      </div>

      <!-- ── 우측: 지원 등록 영역 ── -->
      <div class="lg:flex-1 min-w-0 @container">

        <!-- 학생 미선택 -->
        <div
          v-if="!selectedStudent"
          class="rounded-xl flex items-center justify-center"
          style="background: var(--color-surface); box-shadow: var(--shadow-panel); height: 240px;"
        >
          <p class="text-base" style="color: var(--color-ink-muted);">좌측에서 학생을 선택하세요.</p>
        </div>

        <template v-else>
          <!-- 현재 라운드 지원 현황 -->
          <div
            class="rounded-xl mb-4"
            style="background: var(--color-surface); box-shadow: var(--shadow-panel); padding: 1.25rem 1.5rem;"
          >
            <div class="flex items-center justify-between">
              <h2 class="text-base font-semibold" style="color: var(--color-ink); margin: 0;">
                {{ selectedStudent.name }} 학생의 {{ currentRound.id }}차 라운드 지원 현황
              </h2>
              <button
                class="text-base font-semibold"
                style="padding: 8px 18px; border: none; background: var(--color-brand); color: var(--color-ink-invert); border-radius: 8px; cursor: pointer;"
                :style="{ visibility: showForm ? 'hidden' : 'visible' }"
                @click="openNewForm"
              >+ 새 지원 추가</button>
            </div>

            <div v-if="studentApps.length === 0 && !showForm" class="text-base" style="color: var(--color-ink-muted); margin-top: 12px;">
              등록된 지원이 없습니다.
            </div>

            <div
              v-for="app in studentApps"
              :key="`${app.track_id}`"
              class="flex items-center justify-between gap-2 rounded-lg cursor-pointer"
              style="padding: 8px 12px; border: 1px solid var(--color-line); transition: background 0.1s; margin-top: 10px;"
              :style="{ background: detailApp?.track_id === app.track_id ? 'var(--color-brand-soft)' : 'var(--color-surface-subtle)' }"
              @click="openDetail(app)"
              @mouseenter="e => e.currentTarget.style.background = 'var(--color-brand-soft)'"
              @mouseleave="e => e.currentTarget.style.background = detailApp?.track_id === app.track_id ? 'var(--color-brand-soft)' : 'var(--color-surface-subtle)'"
            >
              <span class="text-base" style="color: var(--color-ink);">
                {{ app.univ_name }} — {{ app.track_name }}
                <span v-if="app.department_name" style="color: var(--color-ink-faint);"> ({{ app.department_name }})</span>
              </span>
              <span class="text-base" style="color: var(--color-ink-muted);">›</span>
            </div>
          </div>

          <!-- 새 지원 등록 폼 -->
          <div
            v-if="showForm"
            class="rounded-xl"
            style="background: var(--color-surface); box-shadow: var(--shadow-panel); padding: 1.5rem;"
          >
            <div class="flex items-center justify-between mb-5">
              <h3 class="text-base font-semibold" style="color: var(--color-ink); margin: 0;">
                <template v-if="editingPrevTrackId">
                  지원 수정 — {{ editingUnivName }} {{ editingTrackName }}
                </template>
                <template v-else>새 지원 등록</template>
              </h3>
              <button
                class="text-base"
                style="background: none; border: none; cursor: pointer; color: var(--color-ink-muted);"
                @click="closeForm"
              >닫기</button>
            </div>

            <!-- 대학 / 모집단위 / 학과명 -->
            <div class="grid grid-cols-1 @3xl:grid-cols-3 gap-4 mb-6">
              <div>
                <label class="block text-base font-medium mb-1.5" style="color: var(--color-ink-faint);">
                  대학 <span style="color: var(--color-danger);">*</span>
                </label>
                <select
                  v-model="form.univId"
                  class="w-full text-base focus:outline-none focus:ring-2 focus:ring-blue-400"
                  style="border: 1px solid var(--color-line); border-radius: 8px; padding: 10px 12px; box-sizing: border-box;"
                  @change="onUnivChange"
                >
                  <option value="">대학 선택</option>
                  <option v-for="u in universities" :key="u.id" :value="u.id">{{ u.univ_name }}</option>
                </select>
              </div>
              <div>
                <label class="block text-base font-medium mb-1.5" style="color: var(--color-ink-faint);">
                  모집단위 <span style="color: var(--color-danger);">*</span>
                </label>
                <select
                  v-model="form.trackId"
                  class="w-full text-base focus:outline-none focus:ring-2 focus:ring-blue-400"
                  style="border: 1px solid var(--color-line); border-radius: 8px; padding: 10px 12px; box-sizing: border-box;"
                  :disabled="!form.univId || tracksLoading"
                  @change="onTrackChange"
                >
                  <option value="">모집단위 선택</option>
                  <option v-for="t in form.tracks" :key="t.id" :value="t.id">{{ t.track_name }}</option>
                </select>
              </div>
              <div>
                <label class="block text-base font-medium mb-1.5" style="color: var(--color-ink-faint);">
                  학과명 <span style="color: var(--color-danger);">*</span>
                </label>
                <input
                  v-model="form.departmentName"
                  type="text"
                  placeholder="예: 컴퓨터공학과"
                  class="w-full text-base focus:outline-none focus:ring-2 focus:ring-blue-400"
                  style="border: 1px solid var(--color-line); border-radius: 8px; padding: 10px 12px; box-sizing: border-box;"
                  :disabled="!form.trackId"
                />
              </div>
            </div>

            <!-- 전형요소 섹션 -->
            <div v-if="contextLoading" class="text-base text-center" style="color: var(--color-ink-muted); padding: 2rem 0;">
              전형요소 로딩 중...
            </div>

            <div v-else-if="areaContext.length > 0">
              <p class="text-base font-semibold mb-4" style="color: var(--color-ink-soft); text-transform: uppercase; letter-spacing: 0.05em;">
                전형요소
              </p>

              <div class="grid gap-4 grid-cols-1 @3xl:grid-cols-2">
                <div
                  v-for="area in areaContext"
                  :key="area.area_id"
                  class="rounded-xl"
                  style="padding: 1rem 1.125rem;"
                  :style="{
                    border: area.editable ? '1px solid var(--color-line)' : '1px solid var(--color-line-soft)',
                    background: area.editable ? 'var(--color-surface)' : 'var(--color-surface-sunken)',
                  }"
                >
                  <!-- 전형요소 헤더 -->
                  <div class="mb-3">
                    <div class="flex items-center justify-between gap-2">
                      <div class="flex items-center gap-2 min-w-0">
                        <span class="text-base font-semibold truncate" style="color: var(--color-ink);">{{ area.area_name }}</span>
                        <span
                          class="text-base flex-shrink-0"
                          style="padding: 2px 8px; border-radius: 6px; background: var(--color-surface-muted); color: var(--color-ink-faint);"
                        >{{ area.calc_type }}</span>
                      </div>
                      <span
                        v-if="!area.editable"
                        class="text-base flex-shrink-0"
                        style="padding: 2px 8px; border-radius: 6px; background: var(--color-caution-soft); color: var(--color-caution-ink);"
                      >관리자 입력 고정</span>
                    </div>
                    <div class="flex items-center justify-between flex-wrap gap-x-3 mt-1">
                      <span class="text-base" style="color: var(--color-ink-muted);">만점 {{ area.max_score }}점</span>
                      <template v-if="scorePreview[area.area_id]">
                        <span v-if="scorePreview[area.area_id].error" class="text-base" style="color: var(--color-danger);">
                          {{ scorePreview[area.area_id].error }}
                        </span>
                        <span
                          v-else-if="scorePreview[area.area_id].score !== null && scorePreview[area.area_id].score !== undefined"
                          class="text-base font-medium"
                          style="color: var(--color-brand);"
                        >
                          예상 {{ formatScore(scorePreview[area.area_id].score) }}점
                          <span v-if="scorePreview[area.area_id].warning" style="color: var(--color-caution);"> ⚠ {{ scorePreview[area.area_id].warning }}</span>
                        </span>
                      </template>
                    </div>
                  </div>

                  <!-- 점수표 -->
                  <div
                    v-if="area.table && area.table.length > 0"
                    :ref="el => setTableRef(el, area.area_id)"
                    class="rounded-lg overflow-hidden overflow-y-auto mb-3"
                    style="border: 1px solid var(--color-line); max-height: 240px;"
                  >
                    <table class="w-full" style="border-collapse: collapse;">
                      <thead class="sticky top-0">
                      <tr style="background: var(--color-surface-sunken); border-bottom: 1px solid var(--color-line);">
                        <th class="text-base font-semibold text-left" style="padding: 8px 12px; color: var(--color-ink-soft);">
                          <template v-if="area.calc_type === 'NUMERIC'">기준값<span v-if="area.unit"> ({{ area.unit }})</span></template>
                          <template v-else>범주</template>
                        </th>

                        <th class="text-base font-semibold text-right whitespace-nowrap w-12" style="padding: 8px 12px; color: var(--color-ink-soft);">
                          점수 (점)
                        </th>
                      </tr>
                      </thead>
                      <tbody>
                        <tr
                            v-for="row in area.table"
                            :key="row.key"
                            :data-highlighted="isHighlighted(area, row.key) || null"
                            style="border-bottom: 1px solid var(--color-line-soft); transition: background 0.3s;"
                            :style="{
                              background: isHighlighted(area, row.key) ? 'var(--color-yellow-soft)' : 'transparent'
                            }"
                        >
                          <td
                              class="text-base text-left break-keep word-break-keep-all min-w-0"
                              style="padding: 8px 12px;"
                              :style="{
                                color: isHighlighted(area, row.key) ? 'var(--color-caution-max)' : 'var(--color-ink-soft)',
                                fontWeight: isHighlighted(area, row.key) ? '600' : '400'
                              }"
                          >
                            {{ row.key }}
                          </td>

                          <td
                              class="text-base text-right whitespace-nowrap w-12"
                              style="padding: 8px 12px;"
                              :style="{
                                color: isHighlighted(area, row.key) ? 'var(--color-caution-max)' : 'var(--color-ink-faint)',
                                fontWeight: isHighlighted(area, row.key) ? '600' : '400'
                              }"
                          >
                            {{ row.score }}
                          </td>
                        </tr>
                      </tbody>
                    </table>
                  </div>

                  <!-- 입력 영역 -->
                  <div>
                    <!-- NUMERIC -->
                    <template v-if="area.calc_type === 'NUMERIC'">
                      <input
                        :value="areaValues[area.area_id] ?? ''"
                        type="number"
                        step="any"
                        class="w-full text-base focus:outline-none focus:ring-2 focus:ring-blue-400"
                        style="border: 1px solid var(--color-line); border-radius: 8px; padding: 9px 12px; box-sizing: border-box;"
                        :style="{ background: area.editable ? 'var(--color-surface)' : 'var(--color-surface-muted)', color: area.editable ? 'var(--color-ink)' : 'var(--color-ink-muted)' }"
                        :disabled="!area.editable"
                        :placeholder="area.editable ? (area.unit ? `데이터 입력 (${area.unit})` : '데이터 입력') : (area.current_values[0] ?? '데이터 없음')"
                        @input="onNumericInput(area, $event.target.value)"
                      />
                    </template>

                    <!-- CATEGORY 단일값 -->
                    <template v-else-if="area.calc_type === 'CATEGORY' && !area.multi_value">
                      <select
                        :value="areaValues[area.area_id] ?? ''"
                        class="w-full text-base focus:outline-none focus:ring-2 focus:ring-blue-400"
                        style="border: 1px solid var(--color-line); border-radius: 8px; padding: 9px 12px; box-sizing: border-box;"
                        :style="{ background: area.editable ? 'var(--color-surface)' : 'var(--color-surface-muted)', color: area.editable ? 'var(--color-ink)' : 'var(--color-ink-muted)' }"
                        :disabled="!area.editable"
                        @change="onCategoryChange(area, $event.target.value)"
                      >
                        <option value="">선택하세요</option>
                        <option v-for="row in area.table" :key="row.key" :value="row.key">{{ row.key }}</option>
                      </select>
                    </template>

                    <!-- CATEGORY 복수값 -->
                    <template v-else-if="area.calc_type === 'CATEGORY' && area.multi_value">
                      <div class="flex flex-col gap-2">
                        <label
                          v-for="row in area.table"
                          :key="row.key"
                          class="flex items-center gap-2 text-base cursor-pointer"
                          :style="{ color: area.editable ? 'var(--color-ink)' : 'var(--color-ink-muted)' }"
                        >
                          <input
                            type="checkbox"
                            :value="row.key"
                            :checked="(areaMultiValues[area.area_id] || []).includes(row.key)"
                            :disabled="!area.editable"
                            class="accent-blue-600"
                            @change="onMultiValueChange(area, row.key, $event.target.checked)"
                          />
                          {{ row.key }}
                        </label>
                      </div>
                    </template>

                    <!-- MANUAL -->
                    <template v-else>
                      <input
                        :value="areaValues[area.area_id] ?? ''"
                        type="number"
                        step="any"
                        class="w-full text-base focus:outline-none focus:ring-2 focus:ring-blue-400"
                        style="border: 1px solid var(--color-line); border-radius: 8px; padding: 9px 12px; box-sizing: border-box;"
                        :style="{ background: area.editable ? 'var(--color-surface)' : 'var(--color-surface-muted)', color: area.editable ? 'var(--color-ink)' : 'var(--color-ink-muted)' }"
                        :disabled="!area.editable"
                        :placeholder="area.editable ? '점수 직접 입력 (점)' : (area.current_values[0] ?? '데이터 없음')"
                        @input="onNumericInput(area, $event.target.value)"
                      />
                    </template>
                  </div>
                </div>
              </div>
            </div>

            <!-- 저장 버튼 -->
            <div class="flex items-center gap-3 mt-6 pt-5" style="border-top: 1px solid var(--color-line-soft);">
              <button
                class="text-base font-semibold disabled:opacity-40"
                style="padding: 10px 24px; border: none; background: var(--color-brand); color: var(--color-ink-invert); border-radius: 8px; cursor: pointer;"
                :disabled="!canSave || saving"
                @click="saveApplication"
              >{{ saving ? (editingPrevTrackId ? '수정 중...' : '등록 중...') : '저장' }}</button>
              <button
                class="text-base"
                style="padding: 10px 20px; border: 1px solid var(--color-line); background: var(--color-surface); color: var(--color-ink-soft); border-radius: 8px; cursor: pointer;"
                @click="closeForm"
              >취소</button>
              <span v-if="saveError" class="text-base" style="color: var(--color-danger);">{{ saveError }}</span>
            </div>
          </div>
        </template>
      </div>
    </div>
  </div>

  <!-- 지원 상세 모달 -->
  <ApplicationDetailModal
    v-if="detailApp"
    :app="detailApp"
    :student-name="selectedStudent?.name ?? ''"
    @close="detailApp = null"
    @edit="onModalEdit"
    @deleted="onModalDeleted"
  />
</template>

<script setup>
import { ref, computed, onMounted, onUnmounted, reactive, watch } from 'vue'
import { onBeforeRouteLeave } from 'vue-router'
import { registerUnsavedGuard } from './unsavedGuard.js'
import { useAuthStore } from '../../stores/auth.js'
import { dialog } from '../common/dialog.js'
import ProductInfoCard from '../common/ProductInfoCard.vue'
import {
  getCurrentRound,
  teacherGetStudents,
  teacherGetApplications,
  teacherGetUniversities,
  teacherGetUnivTracks,
  teacherGetAreaContext,
  teacherAreaScorePreview,
  teacherCreateApplication,
  teacherGetResults,
  teacherGetRoundConfirmation,
  teacherConfirmRound,
  teacherRevokeRoundConfirmation,
} from '../../api/teacher.js'
import HelpBox from '../common/HelpBox.vue'
import ApplicationDetailModal from './ApplicationDetailModal.vue'
import { isKeyMatched, formatScore } from '../../utils/scorePreviewShared.js'
import { canSaveApplication } from '../../logic/teacherApplication.js'

const auth = useAuthStore()

// ── 페이지 상태 ───────────────────────────────────────────────────
const currentRound  = ref(null)
const students      = ref([])
const applications  = ref([])
const universities  = ref([])
const allRounds     = ref([])
const loaded        = ref(false)
const loadError     = ref('')
const confirmation  = ref(null)   // { confirmed, confirmed_at } | null
const confirmActing = ref(false)

const selectedStudent = ref(null)
const showForm        = ref(false)
const saving          = ref(false)
const saveError       = ref('')
const detailApp       = ref(null)

// 수정 모드: null이면 신규, 값이 있으면 기존 track_id
const editingPrevTrackId = ref(null)
const editingUnivName    = ref('')
const editingTrackName   = ref('')

// ── 폼 상태 ───────────────────────────────────────────────────────
const form = reactive({
  univId:         '',
  tracks:         [],
  trackId:        '',
  departmentName: '',
})
const tracksLoading  = ref(false)
const contextLoading = ref(false)
let _trackCtxSeq = 0

// areaValues: { [area_id]: string }  (NUMERIC, MANUAL, CATEGORY 단일)
const areaValues      = ref({})
// areaMultiValues: { [area_id]: string[] }  (CATEGORY 복수)
const areaMultiValues = ref({})
// scorePreview: { [area_id]: { score, matched_keys, warning, error } }
const scorePreview    = ref({})
const areaContext     = ref([])

// 입력 디바운스 타이머
const previewTimers = {}
// 전형요소별 미리보기 요청 순번 — 같은 요소의 요청이 겹치면 마지막 요청의 응답만 쓴다.
// 복수 선택 체크박스를 빠르게 두 개 누르면 첫 요청(값 1개)의 응답이 늦게 도착해 두 번째
// (값 2개) 응답을 덮어써, 실제와 다른 예상 점수가 남았다(2026-10-07 브라우저 실측).
const previewSeqs = {}

const pageTopRef = ref(null)

// 점수표 컨테이너 ref (area_id → DOM element)
const tableRefs = {}
function setTableRef(el, areaId) {
  if (el) tableRefs[areaId] = el
  else delete tableRefs[areaId]
}

watch(scorePreview, () => {
  for (const areaId of Object.keys(tableRefs)) {
    const container = tableRefs[areaId]
    if (!container) continue
    const highlighted = container.querySelector('[data-highlighted]')
    if (!highlighted) continue

    const theadHeight = container.querySelector('thead')?.offsetHeight ?? 0
    const rowTop    = highlighted.offsetTop
    const rowBottom = rowTop + highlighted.offsetHeight
    const visTop    = container.scrollTop + theadHeight
    const visBottom = container.scrollTop + container.clientHeight

    if (rowTop < visTop) {
      container.scrollTo({ top: rowTop - theadHeight, behavior: 'smooth' })
    } else if (rowBottom > visBottom) {
      container.scrollTo({ top: rowBottom - container.clientHeight, behavior: 'smooth' })
    }
  }
}, { deep: true, flush: 'post' })

// ── Computed ──────────────────────────────────────────────────────
const studentApps = computed(() =>
  applications.value.filter(a => a.student_id === selectedStudent.value?.id)
)

function getStudentAppCount(sid) {
  return applications.value.filter(a => a.student_id === sid).length
}

const canSave = computed(() => canSaveApplication({
  hasStudent:      !!selectedStudent.value,
  trackId:         form.trackId,
  hasRound:        !!currentRound.value,
  departmentName:  form.departmentName,
  areaContext:     areaContext.value,
  areaValues:      areaValues.value,
  areaMultiValues: areaMultiValues.value,
}))

// 폼이 열려 있고 사용자가 값을 하나라도 입력한 상태
const isDirty = computed(() => {
  if (!showForm.value) return false
  if (form.trackId) return true
  return (
    Object.values(areaValues.value).some(v => v !== '') ||
    Object.values(areaMultiValues.value).some(arr => arr.length > 0)
  )
})

async function confirmLeave() {
  if (!isDirty.value) return true
  return await dialog.confirm({
    title: '페이지 이동',
    message: '입력 중인 데이터가 있습니다. 저장하지 않고 페이지를 떠나시겠습니까?',
    confirmText: '나가기',
    level: 'warn',
  })
}
// 로그아웃 버튼은 인증을 지우기 전에 이 확인을 부른다(unsavedGuard.js).
onUnmounted(registerUnsavedGuard(confirmLeave))
onBeforeRouteLeave(async () => {
  // 인증이 이미 지워졌으면 통과한다 — 401 강제 로그아웃, 또는 확인을 마친 로그아웃 버튼.
  // 여기서 막으면 학년·반이 지워진 채 담임 화면에 남는다(이슈 #49).
  if (!auth.isTeacher) return true
  return await confirmLeave()
})

// ── 확정 상태 로드 ────────────────────────────────────────────────
async function loadConfirmation() {
  if (!currentRound.value) { confirmation.value = null; return }
  try {
    confirmation.value = await teacherGetRoundConfirmation(currentRound.value.id)
  } catch {
    confirmation.value = null
  }
}

// ── 초기 로드 ─────────────────────────────────────────────────────
async function loadAll() {
  loadError.value = ''
  try {
    const [round, sts, univs, resultsData] = await Promise.all([
      getCurrentRound(),
      teacherGetStudents(),
      teacherGetUniversities(),
      teacherGetResults(),
    ])
    currentRound.value = round
    students.value     = sts
    universities.value = univs
    allRounds.value    = resultsData.rounds

    if (round) {
      applications.value = await teacherGetApplications(round.id)
      await loadConfirmation()
    }
  } catch (e) {
    // 서버 오류를 "진행 중인 라운드 없음" 빈 상태로 위장하지 않는다
    currentRound.value = null
    students.value     = []
    applications.value = []
    universities.value = []
    allRounds.value    = []
    loadError.value = e.response?.data ?? e.message ?? '오류가 발생했습니다'
  } finally {
    loaded.value = true
  }
}

const latestRoundStatus = computed(() => {
  if (currentRound.value) return 'OPEN'
  if (allRounds.value.length === 0) return 'NONE'
  const latest = [...allRounds.value].sort((a, b) => b.id - a.id)[0]
  return latest.status // 'CLOSED' | 'FINALIZED'
})

const helpBox = computed(() => {
  const s = latestRoundStatus.value
  if (s === 'OPEN') {
    return {
      key: 'app-open',
      title: '도움말 — 지원자 등록 방법',
      intro: '우리 반 학생의 지원 대학과 전형요소 값을 입력하는 화면입니다.',
      items: [
        '① 왼쪽 목록에서 학생을 선택하고 ② "+ 새 지원 추가"를 누른 뒤 ③ 대학·모집단위·학과명을 입력하세요.',
        auth.teacherKind === 'graduate'
          ? '④ 전형요소 값을 입력하면 예상 점수가 바로 표시됩니다. 관리자가 이미 넣은 값은 미리 채워지며, 고쳐 저장하면 그 값으로 바뀝니다.'
          : '④ 전형요소 값을 입력하면 예상 점수가 바로 표시됩니다. "관리자 입력 고정" 항목은 관리자가 이미 입력해 둔 값이라 수정할 수 없습니다.',
        '모든 항목을 입력해야 "저장" 버튼이 활성화됩니다. 저장 전에 예상 점수가 맞는지 확인하세요.',
        '저장한 지원은 학생 이름 옆 파란 숫자로 표시됩니다. 지원을 클릭하면 상세 정보를 확인하고 수정하거나 취소할 수 있습니다. 수정 시 대학·모집단위도 변경할 수 있습니다.',
        '모든 학생의 지원 입력을 마쳤으면 오른쪽 위 \'입력 완료 확정\' 버튼을 눌러 주세요. 확정 후 지원을 수정하면 확정이 자동으로 해제되니 다시 확정하면 됩니다.',
      ],
    }
  }
  if (s === 'NONE') {
    return {
      key: 'app-none',
      title: '도움말 — 아직 라운드가 열리지 않았습니다',
      intro: '지원자 등록은 관리자(업무 담당 교사)가 라운드를 열어야 시작할 수 있습니다.',
      items: [
        '라운드가 열리면 이 화면에서 학생을 선택해 지원을 등록할 수 있습니다.',
        '그동안 [학급 관리] 화면에서 우리 반 학생 명단이 맞는지 확인해 두세요.',
      ],
    }
  }
  if (s === 'CLOSED') {
    return {
      key: 'app-closed',
      title: '도움말 — 입력이 마감되었습니다',
      intro: '이번 라운드의 입력 기간이 끝나 지금은 등록·수정할 수 없습니다.',
      items: [
        '관리자가 추천자를 확정하고 있습니다. 라운드가 마감되면 [라운드 결과] 화면에서 결과를 볼 수 있습니다.',
        '수정할 내용이 있으면 관리자에게 라운드를 다시 열어 달라고 요청하세요.',
      ],
    }
  }
  return {
    key: 'app-finalized',
    title: '도움말 — 라운드가 마감되었습니다',
    intro: '이번 라운드의 결과가 확정되었습니다.',
    items: [
      '[라운드 결과] 화면에서 우리 반 학생들의 추천 결과를 확인하세요.',
      '다음 라운드가 열리면 이 화면에서 다시 지원자를 등록할 수 있습니다.',
    ],
  }
})

// ── 학생 선택 ─────────────────────────────────────────────────────
async function selectStudent(s) {
  if (s.id === selectedStudent.value?.id) return
  if (isDirty.value && !(await dialog.confirm({
    title: '학생 이동',
    message: '입력 중인 데이터가 있습니다. 저장하지 않고 다른 학생으로 이동하시겠습니까?',
    confirmText: '이동',
    level: 'warn',
  }))) return
  selectedStudent.value = s
  closeForm()
}

// ── 폼 열기/닫기 ─────────────────────────────────────────────────
function openNewForm() {
  showForm.value = true
  form.univId         = ''
  form.tracks         = []
  form.trackId        = ''
  form.departmentName = ''
  areaContext.value   = []
  areaValues.value    = {}
  areaMultiValues.value = {}
  scorePreview.value  = {}
  saveError.value     = ''
}

function closeForm() {
  showForm.value           = false
  saveError.value          = ''
  editingPrevTrackId.value = null
  editingUnivName.value    = ''
  editingTrackName.value   = ''
}

// ── 대학 선택 → 모집단위 로드 ─────────────────────────────────────
async function onUnivChange() {
  saveError.value     = ''
  form.trackId        = ''
  form.tracks         = []
  areaContext.value   = []
  areaValues.value    = {}
  areaMultiValues.value = {}
  scorePreview.value  = {}

  if (!form.univId) return
  tracksLoading.value = true
  try {
    form.tracks = await teacherGetUnivTracks(form.univId)
  } catch (e) {
    // 조용히 넘기면 모집단위 목록이 빈 채로 남아 "모집단위가 없는 대학"으로 읽힌다
    saveError.value = `모집단위를 불러오지 못했습니다: ${e.response?.data || e.message}`
  } finally {
    tracksLoading.value = false
  }
}

// ── 모집단위 선택 → area-context 로드 ────────────────────────────
async function onTrackChange() {
  const seq = ++_trackCtxSeq
  saveError.value     = ''
  areaContext.value   = []
  areaValues.value    = {}
  areaMultiValues.value = {}
  scorePreview.value  = {}

  if (!form.trackId || !selectedStudent.value) return
  contextLoading.value = true
  try {
    const ctx = await teacherGetAreaContext(selectedStudent.value.id, form.trackId)
    if (seq !== _trackCtxSeq) return
    areaContext.value    = ctx
    initAreaValues(ctx)
    contextLoading.value = false
    // 기저장 값이 있는 항목에 대해 즉시 점수 계산 (테이블 렌더링 후 실행)
    await triggerInitialPreviews(ctx)
  } catch (e) {
    if (seq === _trackCtxSeq) {
      saveError.value = `전형요소 정보를 불러오지 못했습니다: ${e.response?.data || e.message}`
    }
  } finally {
    if (seq === _trackCtxSeq) contextLoading.value = false
  }
}

function initAreaValues(context) {
  const vals      = {}
  const multiVals = {}
  for (const area of context) {
    if (!area.editable) continue
    if (area.multi_value) {
      multiVals[area.area_id] = [...area.current_values]
    } else {
      vals[area.area_id] = area.current_values[0] ?? ''
    }
  }
  areaValues.value      = vals
  areaMultiValues.value = multiVals
}

async function triggerInitialPreviews(context) {
  for (const area of context) {
    const vals = area.editable
      ? getAreaInputValues(area)
      : area.current_values.filter(v => v !== '')
    if (vals.length > 0) {
      await fetchScorePreview(area, vals)
    }
  }
}

// ── 입력 이벤트 ───────────────────────────────────────────────────
function onNumericInput(area, value) {
  areaValues.value = { ...areaValues.value, [area.area_id]: value }
  schedulePreview(area)
}

function onCategoryChange(area, value) {
  areaValues.value = { ...areaValues.value, [area.area_id]: value }
  if (value) fetchScorePreview(area, [value])
  else clearPreview(area)
}

function onMultiValueChange(area, key, checked) {
  const current = [...(areaMultiValues.value[area.area_id] || [])]
  if (checked) {
    if (!current.includes(key)) current.push(key)
  } else {
    const idx = current.indexOf(key)
    if (idx !== -1) current.splice(idx, 1)
  }
  areaMultiValues.value = { ...areaMultiValues.value, [area.area_id]: current }
  if (current.length > 0) fetchScorePreview(area, current)
  else clearPreview(area)
}

function schedulePreview(area, delay = 400) {
  clearTimeout(previewTimers[area.area_id])
  previewTimers[area.area_id] = setTimeout(() => {
    const vals = getAreaInputValues(area)
    if (vals.length > 0 && vals[0] !== '') {
      fetchScorePreview(area, vals)
    } else {
      clearPreview(area)
    }
  }, delay)
}

function getAreaInputValues(area) {
  if (area.multi_value) {
    return areaMultiValues.value[area.area_id] || []
  }
  const v = areaValues.value[area.area_id]
  return v !== undefined && v !== '' ? [String(v)] : []
}

// 미리보기를 지운다 — 순번도 올려, 아직 오는 중인 이전 요청의 응답이 지운 칸을 되살리지 못하게 한다
function clearPreview(area) {
  previewSeqs[area.area_id] = (previewSeqs[area.area_id] ?? 0) + 1
  scorePreview.value = { ...scorePreview.value, [area.area_id]: null }
}

async function fetchScorePreview(area, values) {
  // 모집단위가 바뀐 뒤 늦게 도착한 이전 모집단위의 미리보기는 버린다 —
  // area_id 는 모집단위 사이에 공유되므로 그대로 쓰면 새 모집단위 칸에 옛 점수가 뜬다.
  const seq = _trackCtxSeq
  const areaSeq = (previewSeqs[area.area_id] ?? 0) + 1
  previewSeqs[area.area_id] = areaSeq
  const stale = () => seq !== _trackCtxSeq || areaSeq !== previewSeqs[area.area_id]
  try {
    const result = await teacherAreaScorePreview(area.area_id, Number(form.trackId), values)
    if (stale()) return
    scorePreview.value = { ...scorePreview.value, [area.area_id]: result }
  } catch (e) {
    if (stale()) return
    scorePreview.value = {
      ...scorePreview.value,
      [area.area_id]: { score: null, matched_keys: [], warning: null, error: e.response?.data || e.message },
    }
  }
}

// ── 점수표 하이라이팅 ─────────────────────────────────────────────
function isHighlighted(area, rowKey) {
  const preview = scorePreview.value[area.area_id]
  if (!preview?.matched_keys?.length) return false
  return isKeyMatched(area.calc_type, preview.matched_keys, rowKey)
}

// ── 저장 ──────────────────────────────────────────────────────────
async function saveApplication() {
  if (!canSave.value) return
  saving.value    = true
  saveError.value = ''

  const baseDataEntries = areaContext.value
    .filter(a => a.editable)
    .map(a => {
      const values = a.multi_value
        ? (areaMultiValues.value[a.area_id] || [])
        : [String(areaValues.value[a.area_id] ?? '')].filter(v => v !== '')
      return { area_id: a.area_id, values }
    })
    .filter(e => e.values.length > 0)

  try {
    const body = {
      student_id:        selectedStudent.value.id,
      track_id:          Number(form.trackId),
      round_id:          currentRound.value.id,
      department_name:   form.departmentName,
      base_data_entries: baseDataEntries,
    }
    if (editingPrevTrackId.value !== null) {
      body.prev_track_id = editingPrevTrackId.value
    }
    await teacherCreateApplication(body)
  } catch (e) {
    saveError.value = e.response?.data || e.message
    return
  } finally {
    saving.value = false
  }

  // 저장은 끝났다 — 폼을 닫고 목록을 다시 받는다. 재조회 실패를 저장 실패로 보이면(폼을 연 채
  // saveError 에 띄우면) 다시 누른 저장이, 모집단위를 바꾼 수정이었다면 409 "이미 해당
  // 모집단위에 지원되어 있습니다" 로 막힌다(2026-10-07 감사 B-1). onModalDeleted 와 같은 형태다.
  closeForm()
  pageTopRef.value?.scrollIntoView({ behavior: 'smooth' })
  try {
    applications.value = await teacherGetApplications(currentRound.value.id)
    await loadConfirmation()
  } catch (e) {
    await dialog.alert({
      title: '목록 새로고침 실패',
      message: `저장은 완료됐지만 목록을 다시 불러오지 못했습니다. 화면을 새로 고쳐 주세요.
${e.response?.data || e.message}`,
    })
  }
}

// ── 모달 ──────────────────────────────────────────────────────────
function openDetail(app) {
  detailApp.value = app
}

async function onModalDeleted() {
  detailApp.value = null
  try {
    applications.value = await teacherGetApplications(currentRound.value.id)
    await loadConfirmation()
  } catch (e) {
    // 삭제는 이미 끝났다 — 목록만 낡았다는 것을 알린다
    await dialog.alert({
      title: '목록 새로고침 실패',
      message: `삭제는 완료됐지만 목록을 다시 불러오지 못했습니다. 화면을 새로 고쳐 주세요.
${e.response?.data || e.message}`,
    })
  }
}

async function onModalEdit(app) {
  // 열려 있는 폼에 입력 중인 데이터가 있으면 덮어쓰기 전 확인
  if (isDirty.value && !(await dialog.confirm({
    title: '지원 수정',
    message: '입력 중인 데이터가 있습니다. 저장하지 않고 이 지원의 수정으로 전환하시겠습니까?',
    confirmText: '전환',
    level: 'warn',
  }))) return

  // 수정 모드: 기존 지원 정보로 폼 초기화
  editingPrevTrackId.value = app.track_id
  editingUnivName.value    = app.univ_name
  editingTrackName.value   = app.track_name

  showForm.value           = true
  form.univId              = app.univ_id
  form.tracks              = []
  form.trackId             = ''
  form.departmentName      = app.department_name
  areaContext.value        = []
  areaValues.value         = {}
  areaMultiValues.value    = {}
  scorePreview.value       = {}
  saveError.value          = ''

  // 해당 대학의 모집단위 로드 후 기존 track 선택
  tracksLoading.value = true
  try {
    form.tracks  = await teacherGetUnivTracks(app.univ_id)
    form.trackId = app.track_id
    // area-context 로드 (onTrackChange 로직 직접 수행 — 폼 값 초기화 없이)
    const seq = ++_trackCtxSeq
    contextLoading.value = true
    try {
      const ctx = await teacherGetAreaContext(selectedStudent.value.id, app.track_id)
      if (seq !== _trackCtxSeq) return
      areaContext.value    = ctx
      initAreaValues(ctx)
      contextLoading.value = false
      await triggerInitialPreviews(ctx)
    } finally {
      if (seq === _trackCtxSeq) contextLoading.value = false
    }
  } catch (e) {
    saveError.value = `수정할 지원 정보를 불러오지 못했습니다: ${e.response?.data || e.message}`
  } finally {
    tracksLoading.value = false
  }
}

// ── 확정 핸들러 ───────────────────────────────────────────────────
async function handleConfirm() {
  const ok = await dialog.confirm({
    title: '입력 완료 확정',
    message: '이번 라운드에 우리 반 학생의 지원을 모두 입력했습니까?\n확정 후에도 라운드 종료 전까지 수정할 수 있으며, 지원을 수정하면 확정이 자동으로 해제됩니다.',
    confirmText: '확정',
    level: 'warn',
  })
  if (!ok) return
  confirmActing.value = true
  try {
    await teacherConfirmRound(currentRound.value.id)
    await loadConfirmation()
  } catch (e) {
    await dialog.alert({ title: '오류', message: e.response?.data || e.message })
  } finally {
    confirmActing.value = false
  }
}

async function handleRevokeConfirmation() {
  const ok = await dialog.confirm({
    title: '확정 취소',
    message: '입력 완료 확정을 취소하시겠습니까?',
    confirmText: '취소',
    level: 'warn',
  })
  if (!ok) return
  confirmActing.value = true
  try {
    await teacherRevokeRoundConfirmation(currentRound.value.id)
    await loadConfirmation()
  } catch (e) {
    await dialog.alert({ title: '오류', message: e.response?.data || e.message })
  } finally {
    confirmActing.value = false
  }
}

function fmtLocal(isoStr) {
  if (!isoStr) return ''
  return new Date(isoStr).toLocaleString('ko-KR', { year: 'numeric', month: '2-digit', day: '2-digit', hour: '2-digit', minute: '2-digit' })
}

onMounted(loadAll)
</script>
