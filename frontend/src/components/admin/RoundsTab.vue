<template>
  <div class="py-8 px-4 sm:px-10">

    <!-- 페이지 헤더 -->
    <div class="mb-5">
      <p class="text-base mb-1" style="color: var(--color-ink-muted);">관리자</p>
      <h1 class="text-2xl font-semibold" style="color: var(--color-ink); margin: 0;">라운드 관리</h1>
    </div>

    <!-- 빈 상태 도움말은 "라운드가 없다"가 확인됐을 때만 — 목록을 못 받았을 때 rounds 가 비는 것은
         오류이지 빈 상태가 아니다(목록 자리의 오류 표시와 함께 "첫 라운드 열기 전" 안내가 떴다) -->
    <HelpBox
      v-if="rounds.length === 0 && !roundsLoadError"
      class="mb-5"
      storage-key="rounds-empty"
      :title="HELP_EMPTY.title"
      :intro="HELP_EMPTY.intro"
      :items="HELP_EMPTY.items"
    />

    <div class="flex flex-col lg:flex-row lg:items-start gap-6">

      <!-- ── 좌측: 라운드 목록 ────────────────────────────────── -->
      <div class="flex-shrink-0 flex flex-col w-full lg:w-[300px]">
        <div class="flex items-center justify-between mb-4">
          <h2 class="text-lg font-semibold" style="color: var(--color-ink);">라운드 목록</h2>
          <button
            class="text-base font-medium rounded-lg whitespace-nowrap disabled:opacity-40"
            style="padding: 7px 14px; border: none; background: var(--color-brand); color: var(--color-ink-invert); cursor: pointer;"
            :disabled="openRoundLocked"
            @click="handleOpenRound"
          >+ 라운드 열기</button>
        </div>

        <div class="flex flex-col gap-2">
          <div
            v-for="r in rounds"
            :key="r.id"
            class="rounded-xl transition-all"
            :style="{
              background: 'var(--color-surface)',
              border: selected?.id === r.id ? '1px solid var(--color-brand-line-strong)' : '1px solid var(--color-line)',
              boxShadow: 'var(--shadow-panel-flat)',
            }"
          >
            <!-- 클릭 영역 -->
            <div class="cursor-pointer" style="padding: 14px 16px;" @click="selectRound(r)">
              <p class="text-lg font-semibold" style="color: var(--color-ink); margin: 0;">{{ r.id }}차 라운드</p>

              <div class="mt-1.5 flex items-center justify-start gap-2">
                <span
                  class="text-base font-medium"
                  style="padding: 2px 10px; border-radius: 999px; white-space: nowrap;"
                  :style="{
                    background: r.status === 'OPEN' ? 'var(--color-success-tint)' : r.status === 'CLOSED' ? 'var(--color-brand-tint)' : 'var(--color-violet-tint)',
                    color:      r.status === 'OPEN' ? 'var(--color-success-strong)' : r.status === 'CLOSED' ? 'var(--color-brand-strong)' : 'var(--color-violet)',
                  }"
                >
                  {{ roundStatusLabel(r.status) }}
                </span>

                <!-- 재계산 필요 배지 (F-017). 배지·pill 라벨이라 text-xs 예외 적용 -->
                <span
                  v-if="r.needs_recalc"
                  class="text-xs font-semibold rounded-full whitespace-nowrap"
                  style="padding: 3px 9px; background: var(--color-caution-tint); color: var(--color-caution-strong); border: 1px solid var(--color-caution-line);"
                >재계산 필요</span>

                <span class="text-base" style="color: var(--color-ink-muted);">
                  <template v-if="r.status === 'OPEN'">{{ fmtDt(r.opened_at) }}</template>
                  <template v-else-if="r.status === 'CLOSED'">{{ fmtDt(r.closed_at) }}</template>
                  <template v-else-if="r.status === 'FINALIZED'">{{ fmtDt(r.finalized_at) }}</template>
                </span>

              </div>
            </div>
          </div>

          <!-- 로드 오류 — 서버 오류를 "라운드 없음" 빈 상태로 위장하지 않는다 -->
          <div v-if="roundsLoadError" class="text-base text-center" style="padding: 32px 12px; color: var(--color-danger-ink);">
            라운드 목록을 불러오지 못했습니다:<br>{{ roundsLoadError }}
          </div>
          <div v-else-if="rounds.length === 0" class="text-base text-center" style="padding: 32px 0; color: var(--color-ink-muted);">
            라운드 없음
          </div>
        </div>
      </div>

      <!-- ── 우측: 라운드 상세 ──────────────────────────────────── -->
      <div class="flex-1 min-w-0">
        <div v-if="!selected" class="flex items-center justify-center" style="height: 240px;">
          <p class="text-base" style="color: var(--color-ink-muted);">라운드를 선택하거나 새 라운드를 열어주세요</p>
        </div>

        <template v-else>
          <div class="rounded-xl mb-5"
            style="padding: 18px 22px; background: var(--color-surface); box-shadow: var(--shadow-panel);">
            <div class="flex items-center gap-3 flex-wrap">
              <span class="text-xl font-bold" style="color: var(--color-ink);">{{ selected.id }}차 라운드</span>
              <span
                  class="text-base font-semibold"
                  style="padding: 4px 14px; border: 1px solid; border-radius: 999px;"
                  :style="{
                    background:  selected.status === 'OPEN' ? 'var(--color-success-tint)' : selected.status === 'CLOSED' ? 'var(--color-brand-tint)' : 'var(--color-violet-tint)',
                    color:       selected.status === 'OPEN' ? 'var(--color-success-strong)' : selected.status === 'CLOSED' ? 'var(--color-brand-strong)' : 'var(--color-violet)',
                    borderColor: selected.status === 'OPEN' ? 'var(--color-success-line)' : selected.status === 'CLOSED' ? 'var(--color-brand-line)' : 'var(--color-violet-line)'
                  }"
              >
                {{ roundStatusLabel(selected.status) }}</span>

              <!-- 상태 액션 버튼 -->
              <template v-if="selected.status === 'OPEN'">
                <button
                  class="text-base font-medium rounded-lg whitespace-nowrap disabled:opacity-40"
                  style="padding: 4px 14px; border: 1px solid var(--color-danger-line-strong); background: var(--color-surface); color: var(--color-danger); cursor: pointer;"
                  :disabled="roundActing"
                  @click="handleCloseRound(selected.id)"
                >종료하기</button>
              </template>
              <template v-else-if="selected.status === 'CLOSED'">
                <button
                  class="text-base font-medium rounded-lg whitespace-nowrap disabled:opacity-40"
                  style="padding: 4px 14px; border: 1px solid var(--color-line); background: var(--color-surface); color: var(--color-ink-faint); cursor: pointer;"
                  :disabled="roundActing"
                  @click="handleReopenRound(selected.id)"
                >다시 열기</button>
                <button
                  class="text-base font-medium rounded-lg whitespace-nowrap disabled:opacity-40"
                  style="padding: 4px 14px; border: 1px solid var(--color-violet-line-strong); background: var(--color-surface); color: var(--color-violet); cursor: pointer;"
                  :disabled="roundActing"
                  @click="handleFinalizeRound(selected.id)"
                >마감하기</button>
              </template>

              <!-- 날짜 -->
              <div class="w-full flex gap-1 items-center flex-wrap">
              <span class="text-base" style="color: var(--color-ink-muted);">{{ fmtDt(selected.opened_at) }} 개시</span>
              <span v-if="selected.closed_at" class="text-base" style="color: var(--color-ink-muted);">→ {{ fmtDt(selected.closed_at) }} 입력 종료</span>
              <span v-if="selected.finalized_at" class="text-base" style="color: var(--color-ink-muted);">→ {{ fmtDt(selected.finalized_at) }} 최종 마감</span>
              </div>
            </div>
          </div>

          <!-- 라운드 상세 조회 실패 — 빈 표를 "지원자 없음"으로 읽지 않게 위에 띄운다 -->
          <div
            v-if="detailLoadError"
            class="rounded-xl mb-5 text-base"
            style="padding: 14px 18px; background: var(--color-danger-soft); border: 1px solid var(--color-danger-line); color: var(--color-danger-ink);"
          >이 라운드의 일부 정보를 불러오지 못했습니다 — {{ detailLoadError }}</div>

          <!-- OPEN 라운드 담임 확정 현황 -->
          <div
            v-if="selected.status === 'OPEN' && confirmationStatus"
            class="rounded-xl mb-5"
            style="padding: 18px 22px; background: var(--color-surface); box-shadow: var(--shadow-panel);"
          >
            <p class="text-base font-semibold mb-3" style="color: var(--color-ink-soft); text-transform: uppercase; letter-spacing: 0.05em;">담임 입력 확정 현황</p>
            <template v-if="confirmationStatus.classes.filter(c => !c.confirmed).length === 0">
              <p class="text-base font-semibold" style="color: var(--color-success-strong);">✓ 모든 학급이 입력을 확정했습니다</p>
            </template>
            <template v-else>
              <p class="text-base mb-2" style="color: var(--color-ink-soft);">
                확정:
                <span class="font-semibold" style="color: var(--color-ink);">
                  {{ confirmationStatus.classes.filter(c => c.confirmed).length }} / {{ confirmationStatus.classes.length }} 학급
                </span>
              </p>
              <p class="text-base" style="color: var(--color-caution);">
                미확정: {{ confirmationStatus.classes.filter(c => !c.confirmed).map(classLabel).join(', ') }}
              </p>
            </template>
          </div>

          <HelpBox
            v-if="helpBox"
            :key="helpBox.key"
            class="mb-5"
            :storage-key="helpBox.key"
            :title="helpBox.title"
            :intro="helpBox.intro"
            :items="helpBox.items"
          />

          <!-- 서브탭 -->
          <div class="flex mb-5" style="border-bottom: 1px solid var(--color-line);">
            <button
              v-for="t in subTabs"
              :key="t.key"
              class="text-base font-medium transition-colors"
              style="padding: 10px 20px; border: none; background: none; cursor: pointer; border-bottom: 2px solid transparent; margin-bottom: -1px;"
              :style="{
                borderBottomColor: view === t.key ? 'var(--color-brand)' : 'transparent',
                color: view === t.key ? 'var(--color-brand)' : 'var(--color-ink-faint)',
                fontWeight: view === t.key ? '600' : '400',
              }"
              @click="view = t.key"
            >{{ t.label }}</button>
          </div>

          <!-- ── 지원 현황 탭 ──────────────────────────────── -->
          <div v-if="view === 'apps'">
            <div class="flex items-center justify-between mb-4 flex-wrap gap-2">
              <span class="text-base" style="color: var(--color-ink-faint);">총 {{ apps.length }}건</span>
              <div v-if="selected.status === 'CLOSED'" class="flex items-center gap-3">
                <span v-if="calcMsg" class="text-base font-medium"
                  :style="{ color: calcMsg.ok ? 'var(--color-success)' : 'var(--color-danger)' }">{{ calcMsg.text }}</span>
                <button
                  class="text-base font-semibold rounded-lg whitespace-nowrap disabled:opacity-40"
                  style="padding: 9px 18px; border: none; background: var(--color-indigo); color: var(--color-ink-invert); cursor: pointer;"
                  :disabled="calcLoading || apps.length === 0"
                  @click="handleCalculate"
                >{{ calcLoading ? '계산 중…' : '점수 전체 재계산' }}</button>
              </div>
            </div>

            <div v-if="apps.length === 0" class="text-base text-center" style="padding: 48px 0; color: var(--color-ink-muted);">
              지원자가 없습니다
            </div>

            <div v-for="(group, key) in appsByUniv" :key="key" class="mb-6">
              <h4 class="text-base font-semibold mb-3" style="color: var(--color-ink);">{{ key }}</h4>
              <div class="rounded-xl overflow-hidden"
                style="background: var(--color-surface); box-shadow: var(--shadow-panel);">
                <div class="overflow-x-auto">
                  <table style="border-collapse: collapse; table-layout: fixed; width: 100%; min-width: 910px;">
                    <colgroup>
                      <col style="width: 160px;">
                      <col style="width: 100px;">
                      <col style="width: 90px;">
                      <col style="width: 120px;">
                      <col style="width: 150px;">
                      <col style="width: 110px;">
                      <col style="width: 110px;">
                      <col style="width: 70px;">
                    </colgroup>
                    <thead>
                      <tr style="background: var(--color-surface-sunken); border-bottom: 1px solid var(--color-line);">
                        <th class="text-base font-semibold text-left" style="padding: 13px 18px; color: var(--color-ink-soft);">학생코드</th>
                        <th class="text-base font-semibold text-left" style="padding: 13px 18px; color: var(--color-ink-soft);">학생 이름</th>
                        <th class="text-base font-semibold text-left" style="padding: 13px 18px; color: var(--color-ink-soft);">구분</th>
                        <th class="text-base font-semibold text-left" style="padding: 13px 18px; color: var(--color-ink-soft);">모집단위</th>
                        <th class="text-base font-semibold text-left" style="padding: 13px 18px; color: var(--color-ink-soft);">지원 학과</th>
                        <th class="text-base font-semibold text-center" style="padding: 13px 18px; color: var(--color-ink-soft);">추천</th>
                        <th class="text-base font-semibold text-center" style="padding: 13px 18px; color: var(--color-ink-soft);">포기처리</th>
                        <th class="text-base font-semibold text-left" style="padding: 13px 18px; color: var(--color-ink-soft);">총점</th>
                      </tr>
                    </thead>
                    <tbody>
                      <!-- 키는 학생+모집단위 복합이어야 한다. 한 대학의 두 모집단위에 같은 학생이
                           지원하면 student_id 만으로는 이 묶음 안에서 중복된다 —
                           Vue 가 갱신 때 DOM 노드를 잘못 재사용한다(실제 데이터에서 확인). -->
                      <tr v-for="app in group" :key="`${app.student_id}-${app.track_id}`"
                        class="hover:bg-slate-50"
                        style="border-bottom: 1px solid var(--color-line-soft); transition: background 0.1s;">
                        <td class="text-base" style="padding: 12px 18px; color: var(--color-ink-soft);">
                          <span v-if="app.is_enrolled">{{ app.grade }}학년 {{ app.class_no }}반 {{ app.seq_no }}번</span>
                          <span v-else class="font-mono">{{ app.student_code }}</span>
                        </td>
                        <td class="text-base font-medium" style="padding: 12px 18px; color: var(--color-ink);">{{ app.name }}</td>
                        <td style="padding: 12px 18px;">
                          <span class="text-base font-medium"
                            :style="{ color: app.is_enrolled ? 'var(--color-success)' : 'var(--color-ink-muted)' }">
                            {{ app.is_enrolled ? '재학생' : '졸업생' }}
                          </span>
                        </td>
                        <td class="text-base" style="padding: 12px 18px; color: var(--color-ink);">{{ app.track_name }}</td>
                        <!-- 학과명은 점수에 영향이 없어 라운드 상태와 무관하게 고칠 수 있다 (이슈 #32) -->
                        <td class="text-base" style="padding: 12px 18px; color: var(--color-ink-soft);" @click.stop>
                          <div v-if="isEditingDept(app)" class="flex flex-col gap-1.5" style="min-width: 0;">
                            <input
                              v-model="editingDeptName"
                              class="text-base"
                              style="padding: 4px 10px; border: 1px solid var(--color-brand-line-strong); border-radius: 6px; width: 100%; min-width: 0; box-sizing: border-box;"
                              placeholder="학과명"
                              @keyup.enter="saveDept(app)"
                              @keyup.esc="cancelDeptEdit"
                            />
                            <div class="flex gap-1.5 flex-wrap">
                              <button
                                class="text-base whitespace-nowrap"
                                style="flex: 0 0 auto; padding: 4px 10px; border: 1px solid var(--color-brand); border-radius: 6px; background: var(--color-brand); color: var(--color-ink-invert); cursor: pointer;"
                                :disabled="savingDept || !editingDeptName.trim()"
                                @click="saveDept(app)"
                              >저장</button>
                              <button
                                class="text-base whitespace-nowrap"
                                style="flex: 0 0 auto; padding: 4px 10px; border: 1px solid var(--color-line-strong); border-radius: 6px; background: var(--color-surface); color: var(--color-ink-faint); cursor: pointer;"
                                :disabled="savingDept"
                                @click="cancelDeptEdit"
                              >취소</button>
                            </div>
                          </div>
                          <button
                            v-else
                            class="text-base text-left"
                            style="border: none; background: none; color: var(--color-ink-soft); cursor: pointer; padding: 0; text-decoration: underline dotted var(--color-ink-ghost); text-underline-offset: 3px;"
                            title="학과명 수정 (점수에 영향 없음)"
                            @click="startDeptEdit(app)"
                          >{{ app.department_name || '—' }}</button>
                        </td>
                        <td class="text-base text-center" style="padding: 12px 18px;">
                          <span v-if="app.abandoned" style="color: var(--color-ink-ghost);">-</span>
                          <span v-else-if="selected.status === 'FINALIZED' && app.recommended"
                            class="text-base font-semibold" style="color: var(--color-success);">추천 확정</span>
                          <span v-else-if="selected.status === 'FINALIZED' && !app.recommended"
                            class="text-base font-semibold" style="color: var(--color-danger);">미선발</span>
                          <span v-else style="color: var(--color-ink-ghost);">-</span>
                        </td>
                        <td class="text-center" style="padding: 12px 18px;">
                          <span v-if="app.abandoned" class="text-base font-semibold" style="color: var(--color-danger);">포기됨</span>
                          <button
                            v-else-if="selected.status === 'FINALIZED' && app.recommended"
                            class="text-base rounded-lg whitespace-nowrap"
                            style="padding: 5px 12px; border: 1px solid var(--color-danger-line-strong); background: var(--color-surface); color: var(--color-danger); cursor: pointer;"
                            @click="handleAbandon(app)"
                          >포기하기</button>
                          <span v-else style="color: var(--color-ink-ghost);">-</span>
                        </td>
                        <td class="text-base text-left font-semibold" style="padding: 12px 18px; color: var(--color-ink);">
                          {{ appTotalScore(app) }}
                        </td>
                      </tr>
                    </tbody>
                  </table>
                </div>
              </div>
            </div>
          </div>

          <!-- ── 결과 탭 ──────────────────────────────────── -->
          <div v-if="view === 'results'">
            <!-- 재계산 필요 경고 (F-017) — 마감 후 기초데이터가 바뀌면 총점이 낡는다.
                 백엔드도 추천 확정·마감을 막지만, 여기서 먼저 알린다. -->
            <div
              v-if="selected.needs_recalc"
              class="text-base rounded-lg mb-3"
              style="padding: 12px 14px; background: var(--color-caution-soft); border: 1px solid var(--color-caution-line); color: var(--color-caution-ink);"
            >
              라운드 종료 후 기초 데이터가 변경되어 <strong>표시된 총점·순위가 최신이 아닙니다.</strong>
              위의 "점수 전체 재계산"을 눌러 반영하세요. 재계산 전에는 추천 확정(수동·자동)과 라운드 마감이 차단됩니다.
            </div>
            <div class="sticky top-0 z-10" style="padding: 10px 0; margin: -10px 0 6px;">
              <div class="flex items-center gap-3 mb-3 flex-wrap">
                <select
                  v-model="selectedTrackId"
                  class="text-base rounded-lg focus:outline-none focus:ring-2 focus:ring-blue-400"
                  style="border: 1px solid var(--color-line); padding: 9px 12px; color: var(--color-ink);"
                >
                  <option value="">전체 대학</option>
                  <option v-for="t in tracksInRound" :key="t.id" :value="t.id">
                    {{ t.univ_name }} {{ t.track_name }}
                  </option>
                </select>
                <button
                  class="text-base font-medium rounded-lg whitespace-nowrap"
                  style="padding: 9px 16px; border: 1px solid var(--color-line); background: var(--color-surface); color: var(--color-ink-soft); cursor: pointer;"
                  @click="refreshResults"
                >새로고침</button>
                <span style="color: var(--color-ink-ghost); user-select: none;">|</span>
                <button
                  v-if="selected.status === 'CLOSED'"
                  class="text-base font-semibold rounded-lg whitespace-nowrap disabled:opacity-40"
                  style="padding: 9px 16px; border: none; background: var(--color-caution); color: var(--color-ink-invert); cursor: pointer;"
                  :disabled="autoRecommendActing"
                  @click="handleAutoRecommend"
                >자동 추천 확정</button>
                <button
                  class="text-base font-medium rounded-lg whitespace-nowrap disabled:opacity-40"
                  style="padding: 9px 16px; border: none; background: var(--color-emerald); color: var(--color-ink-invert); cursor: pointer;"
                  :disabled="results.length === 0 || downloading"
                  @click="downloadExcel"
                >이 라운드 지원자 명단</button>
                <button
                  class="text-base font-medium rounded-lg whitespace-nowrap disabled:opacity-40"
                  style="padding: 9px 16px; border: none; background: var(--color-brand); color: var(--color-ink-invert); cursor: pointer;"
                  :disabled="selected.status !== 'FINALIZED' || downloadingSummary"
                  @click="downloadSummary"
                >이 라운드 선발 현황</button>
              </div>

              <div v-if="results.length > 0" class="flex gap-2">
                <button
                  class="text-base font-medium rounded-lg whitespace-nowrap"
                  :style="{
                    padding: '6px 14px', cursor: 'pointer',
                    border: '1px solid',
                    borderColor: rankView === 'track' ? 'var(--color-brand)' : 'var(--color-line)',
                    background: rankView === 'track' ? 'var(--color-brand)' : 'var(--color-surface)',
                    color: rankView === 'track' ? 'var(--color-ink-invert)' : 'var(--color-ink-soft)',
                  }"
                  @click="rankView = 'track'"
                >모집단위별 순위</button>
                <button
                  class="text-base font-medium rounded-lg whitespace-nowrap"
                  :style="{
                    padding: '6px 14px', cursor: 'pointer',
                    border: '1px solid',
                    borderColor: rankView === 'univ' ? 'var(--color-brand)' : 'var(--color-line)',
                    background: rankView === 'univ' ? 'var(--color-brand)' : 'var(--color-surface)',
                    color: rankView === 'univ' ? 'var(--color-ink-invert)' : 'var(--color-ink-soft)',
                  }"
                  @click="rankView = 'univ'"
                >대학 전체 순위</button>
              </div>
            </div>

            <!-- 자동 추천 확정 결과 표시 -->
            <div v-if="autoRecommendResult" class="mb-5 rounded-xl" style="padding: 16px 20px; background: var(--color-surface); box-shadow: var(--shadow-panel);">
              <div v-if="autoRecommendScope" class="text-base mb-2" style="color: var(--color-ink-faint);">
                처리 범위: {{ autoRecommendScope }}
              </div>
              <div v-if="autoRecommendResult.confirmed.length > 0" class="text-base font-semibold mb-2" style="color: var(--color-success-strong);">
                {{ autoRecommendResult.confirmed.length }}개 모집단위 {{ autoRecommendResult.confirmed.reduce((s, c) => s + c.count, 0) }}명 추천 확정
              </div>
              <div v-if="autoRecommendResult.confirmed.length === 0 && autoRecommendResult.manual.length === 0" class="text-base" style="color: var(--color-ink-muted);">
                자동 확정 대상 없음 (정원 소진 또는 후보 없음)
              </div>
              <div v-if="autoRecommendResult.manual.length > 0" class="rounded-lg mt-2" style="padding: 12px 16px; background: var(--color-caution-soft); border: 1px solid var(--color-caution-line-strong);">
                <p class="text-base font-semibold mb-2" style="color: var(--color-caution-ink);">수동 확인 필요</p>
                <!-- 공백은 보간 안에 둔다 — `<template>` 첫 자식의 공백은 Vue 공백 정리가 지워
                     "가대학가모집단위"로 붙어 나왔다 -->
                <div v-for="(m, i) in autoRecommendResult.manual" :key="i" class="text-base" style="color: var(--color-caution-deep);">
                  {{ m.univ_name }}{{ m.track_name ? ' ' + m.track_name : ' (대학 전체)' }} — {{ m.reason }}
                </div>
              </div>
            </div>

            <div v-if="results.length === 0" class="text-base text-center" style="padding: 48px 0; color: var(--color-ink-muted);">
              결과가 없습니다. 점수 계산을 먼저 실행하세요.
            </div>

            <div v-for="(group, key) in resultsByView" :key="key" class="mb-6">
              <div class="flex items-center gap-3 mb-3 flex-wrap">
                <h4 class="text-base font-semibold" style="color: var(--color-ink); margin: 0;">{{ key }}</h4>
                <span class="text-base" style="color: var(--color-ink-muted);">
                  <template v-if="group.totalQuota != null">
                    대학 정원 {{ group.totalQuota }}명 / 잔여 {{ group.univRemaining }}석
                  </template>
                  <template v-else>대학 정원 무제한</template>
                  <template v-if="rankView === 'track'">
                    <span style="margin: 0 6px; color: var(--color-ink-pale);">|</span>
                    <template v-if="group.unitQuota != null">
                      모집단위 정원 {{ group.unitQuota }}명 / 잔여 {{ group.remaining }}석
                    </template>
                    <template v-else>모집단위 정원 무제한</template>
                  </template>
                </span>
                <button
                  v-if="selected.status === 'CLOSED' && univAutoButtonKeys.has(key)"
                  class="text-base font-medium rounded-lg whitespace-nowrap disabled:opacity-40"
                  style="padding: 6px 14px; border: 1px solid var(--color-caution-line-strong); background: var(--color-caution-soft); color: var(--color-caution-ink); cursor: pointer;"
                  :disabled="autoRecommendActing"
                  @click="handleAutoRecommendUniv(group)"
                >{{ group.univName }} 전체 자동 추천</button>
              </div>
              <div class="rounded-xl overflow-hidden"
                style="background: var(--color-surface); box-shadow: var(--shadow-panel);">
                <div class="overflow-x-auto">
                  <table style="border-collapse: collapse; table-layout: fixed; width: 100%; min-width: 1106px;">
                    <colgroup>
                      <col style="width: 36px;">
                      <col style="width: 70px;">
                      <col style="width: 140px;">
                      <col style="width: 100px;">
                      <col style="width: 90px;">
                      <col style="width: 190px;">
                      <col style="width: 90px;">
                      <col style="width: 120px;">
                      <col style="width: 110px;">
                      <col style="width: 160px;">
                    </colgroup>
                    <thead>
                      <tr style="background: var(--color-surface-sunken); border-bottom: 1px solid var(--color-line);">
                        <th style="padding: 13px 8px;"></th>
                        <th class="text-base font-semibold text-center" style="padding: 13px 16px; color: var(--color-ink-soft);">순위</th>
                        <th class="text-base font-semibold text-left" style="padding: 13px 18px; color: var(--color-ink-soft);">학생코드</th>
                        <th class="text-base font-semibold text-left" style="padding: 13px 18px; color: var(--color-ink-soft);">학생 이름</th>
                        <th class="text-base font-semibold text-left" style="padding: 13px 18px; color: var(--color-ink-soft);">구분</th>
                        <th class="text-base font-semibold text-left" style="padding: 13px 18px; color: var(--color-ink-soft);">{{ rankView === 'track' ? '지원 학과' : '모집단위 · 지원 학과' }}</th>
                        <th class="text-base font-semibold text-left" style="padding: 13px 18px; color: var(--color-ink-soft);">총점</th>
                        <th class="text-base font-semibold text-center" style="padding: 13px 18px; color: var(--color-ink-soft);">추천</th>
                        <th class="text-base font-semibold text-center" style="padding: 13px 18px; color: var(--color-ink-soft);">포기처리</th>
                        <th class="text-base font-semibold text-center" style="padding: 13px 18px; color: var(--color-ink-soft);">미선발</th>
                      </tr>
                    </thead>
                    <tbody>
                      <!-- 같은 이유의 복합 키. 바로 아래 toggleRow 도 같은 조합을 쓴다. -->
                      <template v-for="r in group.results" :key="`${r.student_id}-${r.track_id}`">
                        <tr
                          class="cursor-pointer res-row"
                          :style="{
                            borderBottom: '1px solid var(--color-line-soft)',
                            // -50 계열은 흰 카드 위에서 흰색과 구분되지 않는다(채널당 최대 20/255 차이).
                            // 담임 [라운드 결과]와 같은 -100 계열로 맞춘다. 셋 다 이 앱의 배지 색이다.
                            //
                            // 색은 tr 이 아니라 td 에 칠한다(아래 .res-row td). 이 표에는 아직
                            // sticky 셀이 없어 tr 에 줘도 지금은 동작하지만, 학과명 편집기로 행
                            // 높이가 바뀌므로 sticky 를 붙이는 순간 담임 [라운드 결과]에서 겪은
                            // 리페인트 누락이 그대로 재현된다. src/docs/13_frontend_pitfalls.md §1.
                            '--row-bg':
                              selected.status === 'FINALIZED' && (r.abandoned || !r.recommended) ? 'var(--color-danger-tint)' :
                              selected.status === 'FINALIZED' && r.recommended && !r.abandoned ? 'var(--color-success-tint)' :
                              tieSet.has(`${r.student_id}-${r.track_id}`) ? 'var(--color-caution-tint)' :
                              undefined,
                          }"
                          @click="toggleRow(`${r.student_id}-${r.track_id}`)"
                        >
                          <td class="text-base text-center" style="padding: 12px 8px; color: var(--color-ink-muted); user-select: none;">
                            {{ expandedRows[`${r.student_id}-${r.track_id}`] ? '▼' : '▶' }}
                          </td>
                          <td class="text-base text-center" style="padding: 12px 16px; color: var(--color-ink-soft);">{{ rankView === 'track' ? (r.track_rank ?? '-') : (r.ranking ?? '-') }}</td>
                          <td class="text-base" style="padding: 12px 18px; color: var(--color-ink-soft); max-width: 160px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;">
                            <span v-if="r.is_enrolled">{{ r.grade }}학년 {{ r.class_no }}반 {{ r.seq_no }}번</span>
                            <span v-else class="font-mono">{{ r.student_code }}</span>
                          </td>
                          <td class="text-base font-medium" style="padding: 12px 18px; color: var(--color-ink); max-width: 100px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;">{{ r.name }}</td>
                          <td style="padding: 12px 18px;">
                            <span class="text-base font-medium"
                              :style="{ color: r.is_enrolled ? 'var(--color-success)' : 'var(--color-ink-muted)' }">
                              {{ r.is_enrolled ? '재학생' : '졸업생' }}
                            </span>
                          </td>
                          <td style="padding: 12px 18px; overflow: hidden;">
                            <div v-if="rankView === 'univ'" class="text-base font-medium" style="color: var(--color-ink); overflow: hidden; text-overflow: ellipsis; white-space: nowrap;">{{ r.track_name }}</div>
                            <!-- 학과명 인라인 수정 (이슈 #32). 두 보기 모두 같은 편집기를 쓴다 -->
                            <div v-if="isEditingDept(r)" class="flex flex-col gap-1.5" style="min-width: 0;" @click.stop>
                              <input
                                v-model="editingDeptName"
                                class="text-base"
                                style="padding: 4px 10px; border: 1px solid var(--color-brand-line-strong); border-radius: 6px; width: 100%; min-width: 0; box-sizing: border-box;"
                                placeholder="학과명"
                                @keyup.enter="saveDept(r)"
                                @keyup.esc="cancelDeptEdit"
                              />
                              <div class="flex gap-1.5 flex-wrap">
                                <button
                                  class="text-base whitespace-nowrap"
                                  style="flex: 0 0 auto; padding: 4px 10px; border: 1px solid var(--color-brand); border-radius: 6px; background: var(--color-brand); color: var(--color-ink-invert); cursor: pointer;"
                                  :disabled="savingDept || !editingDeptName.trim()"
                                  @click="saveDept(r)"
                                >저장</button>
                                <button
                                  class="text-base whitespace-nowrap"
                                  style="flex: 0 0 auto; padding: 4px 10px; border: 1px solid var(--color-line-strong); border-radius: 6px; background: var(--color-surface); color: var(--color-ink-faint); cursor: pointer;"
                                  :disabled="savingDept"
                                  @click="cancelDeptEdit"
                                >취소</button>
                              </div>
                            </div>
                            <button
                              v-else
                              class="text-base text-left"
                              :style="{ border: 'none', background: 'none', padding: 0, cursor: 'pointer', display: 'block', width: '100%', overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap', color: rankView === 'univ' ? 'var(--color-ink-muted)' : 'var(--color-ink-soft)', textDecoration: 'underline dotted var(--color-ink-ghost)', textUnderlineOffset: '3px' }"
                              title="학과명 수정 (점수에 영향 없음)"
                              @click.stop="startDeptEdit(r)"
                            >{{ r.department_name || '—' }}</button>
                          </td>
                          <td class="text-base text-left font-semibold" style="padding: 12px 18px; color: var(--color-ink);">
                            {{ formatScore(r.total_score) }}
                          </td>
                          <td class="text-center" style="padding: 12px 18px;" @click.stop>
                            <div class="flex flex-col items-center gap-1">
                            <span v-if="r.abandoned" class="text-base font-semibold" style="color: var(--color-danger-ink);">포기됨</span>
                            <template v-else-if="r.recommended">
                              <span class="text-base font-semibold" style="color: var(--color-success-ink);">추천 확정됨</span>
                              <button
                                v-if="selected.status === 'CLOSED'"
                                class="text-base rounded-lg whitespace-nowrap disabled:opacity-40"
                                style="padding: 3px 10px; border: 1px solid var(--color-danger-line-strong); background: var(--color-surface); color: var(--color-danger); cursor: pointer;"
                                :disabled="resultActing"
                                @click="handleUnrecommend(r)"
                              >추천 취소</button>
                            </template>
                            <button
                              v-else-if="selected.status === 'CLOSED' && !r.excluded"
                              class="text-base font-semibold rounded-lg whitespace-nowrap disabled:opacity-40"
                              style="padding: 5px 12px; border: none; background: var(--color-success); color: var(--color-ink-invert); cursor: pointer;"
                              :disabled="resultActing"
                              @click="handleRecommend(r)"
                            >추천 확정</button>
                            <span v-else-if="selected.status === 'CLOSED' && r.excluded" style="color: var(--color-ink-ghost);">-</span>
                            <span v-else-if="selected.status === 'FINALIZED'" class="text-base font-semibold" style="color: var(--color-danger-ink);">미선발</span>
                            <span v-else class="text-base font-semibold" style="color: var(--color-ink-muted);">-</span>
                            </div>
                          </td>
                          <td class="text-center" style="padding: 12px 18px;" @click.stop>
                            <button
                              v-if="r.recommended && !r.abandoned && selected.status === 'FINALIZED'"
                              class="text-base rounded-lg whitespace-nowrap"
                              style="padding: 5px 12px; border: 1px solid var(--color-danger-line-strong); background: var(--color-surface); color: var(--color-danger); cursor: pointer;"
                              @click="handleAbandon(r)"
                            >포기하기</button>
                            <span v-else style="color: var(--color-ink-ghost);">-</span>
                          </td>
                          <td class="text-center" style="padding: 12px 18px;" @click.stop>
                            <div class="flex flex-col items-center gap-1">
                            <template v-if="r.excluded">
                              <span class="text-base font-semibold" :title="r.excluded_reason" style="color: var(--color-caution-ink);">미선발</span>
                              <button
                                v-if="selected.status === 'CLOSED'"
                                class="text-base rounded-lg whitespace-nowrap disabled:opacity-40"
                                style="padding: 3px 10px; border: 1px solid var(--color-caution-line-strong); background: var(--color-surface); color: var(--color-caution-ink); cursor: pointer;"
                                :disabled="resultActing"
                                @click="handleClearExclusion(r)"
                              >미선발 해제</button>
                            </template>
                            <button
                              v-else-if="selected.status === 'CLOSED'"
                              class="text-base rounded-lg whitespace-nowrap disabled:opacity-40"
                              style="padding: 5px 12px; border: 1px solid var(--color-caution-line-strong); background: var(--color-surface); color: var(--color-caution-ink); cursor: pointer;"
                              :disabled="resultActing"
                              @click="startExclude(r)"
                            >미선발 처리</button>
                            <span v-else style="color: var(--color-ink-ghost);">-</span>
                            </div>
                          </td>
                        </tr>
                        <!-- 전형요소 점수 상세 -->
                        <!-- 이 행도 배경을 td 에 둔다 — v-if 로 나타났다 사라지며 표 높이를
                             바꾸므로 같은 규칙을 따른다. 13_frontend_pitfalls.md §1 -->
                        <tr v-if="expandedRows[`${r.student_id}-${r.track_id}`]"
                          style="border-bottom: 1px solid var(--color-line-soft);">
                          <td colspan="10" style="padding: 14px 36px; background: var(--color-surface-sunken);">
                            <div class="flex flex-wrap gap-x-6 gap-y-2">
                              <div v-for="area in areas" :key="area.id" class="flex items-center gap-2">
                                <span class="text-base" style="color: var(--color-ink-faint);">{{ area.name }}</span>
                                <span class="text-base font-semibold" style="color: var(--color-ink);">{{ getAreaScore(r, area.id) }}</span>
                              </div>
                            </div>
                          </td>
                        </tr>
                      </template>
                    </tbody>
                  </table>
                </div>
              </div>
            </div>
          </div>

        </template>
      </div>
    </div>
  </div>

  <!-- 미선발 처리 모달 -->
  <Teleport to="body">
    <div
      v-if="showExcludeModal"
      class="fixed inset-0 flex items-center justify-center"
      style="background: var(--color-scrim); z-index: 60;"
      role="dialog"
      aria-modal="true"
      @keydown.escape="showExcludeModal = false"
    >
      <div
        class="bg-surface flex flex-col"
        style="border-radius: 14px; box-shadow: var(--shadow-popover); width: 100%; max-width: 480px; margin: 0 16px; padding: 1.5rem 1.75rem;"
      >
        <h2 class="text-lg font-semibold mb-1" style="margin: 0; color: var(--color-caution-ink);">미선발 처리</h2>
        <p class="text-base mb-4" style="color: var(--color-ink-soft);">
          <span class="font-semibold" style="color: var(--color-ink);">{{ excludeTarget?.name }}</span> 학생을 이번 라운드에서 미선발 처리합니다.
        </p>
        <label class="block text-base font-medium mb-1.5" style="color: var(--color-ink-faint);">미선발 사유 <span style="color: var(--color-danger);">*</span></label>
        <input
          v-model="excludeReasonDraft"
          type="text"
          placeholder="미선발 사유를 입력하세요"
          class="text-base w-full"
          style="border: 1px solid var(--color-caution-line-strong); border-radius: 8px; padding: 9px 12px; box-sizing: border-box; outline: none;"
          @keyup.enter="confirmExclude"
        />
        <div class="flex justify-end gap-2 mt-5">
          <button
            class="text-base rounded-lg whitespace-nowrap"
            style="padding: 9px 18px; border: 1px solid var(--color-line); background: var(--color-surface); color: var(--color-ink-faint); cursor: pointer;"
            @click="showExcludeModal = false"
          >취소</button>
          <button
            class="text-base font-semibold rounded-lg whitespace-nowrap disabled:opacity-40"
            style="padding: 9px 18px; border: none; background: var(--color-caution); color: var(--color-ink-invert); cursor: pointer;"
            :disabled="!excludeReasonDraft.trim() || resultActing"
            @click="confirmExclude"
          >{{ resultActing ? '처리 중...' : '미선발 확정' }}</button>
        </div>
      </div>
    </div>
  </Teleport>

  <!-- 미결정 지원자 안내 모달 -->
  <Teleport to="body">
    <div
      v-if="showUndecidedModal"
      class="fixed inset-0 flex items-center justify-center"
      style="background: var(--color-scrim); z-index: 60;"
      role="dialog"
      aria-modal="true"
    >
      <div
        class="bg-surface flex flex-col"
        style="border-radius: 14px; box-shadow: var(--shadow-popover); width: 100%; max-width: 680px; margin: 0 16px; padding: 1.5rem 1.75rem; max-height: 80vh;"
      >
        <h2 class="text-lg font-semibold mb-1" style="margin: 0; color: var(--color-danger-deep);">마감할 수 없습니다</h2>
        <p class="text-base mb-1" style="color: var(--color-ink-soft); line-height: 1.6;">
          아래 지원자는 추천도 미선발도 결정되지 않았습니다.<br>
          각 지원자를 추천 확정하거나 미선발 처리한 후 다시 마감하세요.
        </p>
        <p class="text-base font-semibold mb-3" style="color: var(--color-ink);">총 {{ undecidedList.length }}명</p>
        <div class="overflow-y-auto" style="max-height: 380px;">
          <div class="overflow-x-auto">
            <table class="w-full min-w-max" style="border-collapse: collapse;">
              <thead>
                <tr style="background: var(--color-surface-sunken); border-bottom: 1px solid var(--color-line); position: sticky; top: 0;">
                  <th class="text-base font-semibold text-left" style="padding: 11px 16px; color: var(--color-ink-soft); width: 110px;">학년/반</th>
                  <th class="text-base font-semibold text-left" style="padding: 11px 16px; color: var(--color-ink-soft); width: 140px;">학생코드</th>
                  <th class="text-base font-semibold text-left" style="padding: 11px 16px; color: var(--color-ink-soft); width: 100px;">이름</th>
                  <th class="text-base font-semibold text-left" style="padding: 11px 16px; color: var(--color-ink-soft); width: 150px;">대학</th>
                  <th class="text-base font-semibold text-left" style="padding: 11px 16px; color: var(--color-ink-soft); width: 150px;">모집단위</th>
                </tr>
              </thead>
              <tbody>
                <tr
                  v-for="u in undecidedList"
                  :key="`${u.student_code}-${u.univ_name}-${u.track_name}`"
                  style="border-bottom: 1px solid var(--color-line-soft);"
                >
                  <!-- 졸업생은 학년·반이 없다(서버가 null 로 보낸다) -->
                  <td class="text-base" style="padding: 10px 16px; color: var(--color-ink-soft);">{{ u.grade != null ? `${u.grade}학년 ${u.class_no}반` : '졸업생' }}</td>
                  <td class="text-base font-mono" style="padding: 10px 16px; color: var(--color-ink-soft);">{{ u.student_code }}</td>
                  <td class="text-base font-medium" style="padding: 10px 16px; color: var(--color-ink);">{{ u.student_name }}</td>
                  <td class="text-base" style="padding: 10px 16px; color: var(--color-ink);">{{ u.univ_name }}</td>
                  <td class="text-base" style="padding: 10px 16px; color: var(--color-ink-soft);">{{ u.track_name }}</td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>
        <div class="flex justify-end mt-5">
          <button
            class="text-base font-semibold rounded-lg"
            style="padding: 9px 20px; border: none; background: var(--color-brand); color: var(--color-ink-invert); cursor: pointer;"
            @click="showUndecidedModal = false"
          >닫기</button>
        </div>
      </div>
    </div>
  </Teleport>
</template>

<script setup>
import { ref, computed, watch, onMounted, inject } from 'vue'
import {
  getRounds, openRound, closeRound, reopenRound, finalizeRound,
  calculateScores, getResults, recommendResult, unrecommendResult,
  getApplications, abandonApplication,
  excludeApplication, clearApplicationExclusion, updateApplicationDepartment,
  getAreas,
  exportResultsExcel,
  exportRoundSummary,
  getQuotaStats,
  autoRecommend,
  autoRecommendUniv,
  blobErrMsg,
  getRoundConfirmationStatus,
} from '../../api/admin.js'
import HelpBox from '../common/HelpBox.vue'
import { dialog } from '../common/dialog.js'
import { roundStatusLabel } from '../../data/roundStatus.js'
import { formatScore } from '../../utils/scorePreviewShared.js'
import { buildResultsView, buildTrackQuotaMap, sortGroups } from '../../logic/rankResults.js'

const HELP_EMPTY = {
  title: '도움말 — 첫 라운드 열기 전 확인하세요',
  intro: '라운드는 한 번의 추천 진행 단위입니다. 라운드를 열면 담임교사가 지원자를 등록할 수 있게 됩니다.',
  items: [
    '라운드를 열기 전에 학급, 학생 명단, 전형요소, 대학 설정이 모두 끝났는지 확인하세요.',
    { text: '특히 전형요소는 라운드가 종료된 뒤에는 수정할 수 없으니 반드시 먼저 완성하세요.', warn: true },
    '준비가 끝났으면 "+ 라운드 열기"를 누르세요.',
  ],
}

function fmtDt(s) {
  if (!s) return ''
  const d = new Date(s)
  const pad = n => String(n).padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth()+1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`
}

const refreshSidebarRound = inject('refreshRound', () => {})

const rounds  = ref([])
const selected = ref(null)
const view    = ref('apps')
const loading = ref(false)

const apps    = ref([])
const results = ref([])
const areas   = ref([])

const roundsLoadError    = ref('')
// 라운드 상세의 조회 실패 — **출처별로** 둔다. 하나를 공유하면 한 로더의 성공이 다른
// 로더의 실패를 지워, 빈 표가 "지원자 없음"으로 읽힌다(2026-10-07 수정 감사 B-1').
// 각 로더가 자기 칸만 채우고 지운다.
const loadErrors = ref({ apps: '', results: '', areas: '' })
const LOAD_ERROR_LABEL = { apps: '지원 목록', results: '결과', areas: '전형요소' }
const detailLoadError = computed(() => Object.entries(loadErrors.value)
  .filter(([, msg]) => msg)
  .map(([k, msg]) => `${LOAD_ERROR_LABEL[k]}: ${msg}`)
  .join(' / '))
function setLoadError(key, e) {
  loadErrors.value = { ...loadErrors.value, [key]: e ? (e.response?.data || e.message || String(e)) : '' }
}
const roundActing        = ref(false)
// 결과 행 단위 조작(추천 확정/취소, 미선발 처리/해제) 공용 진행 플래그.
// 정원 마지막 한 자리에서 두 번 클릭하면 첫 요청은 성공하는데 두 번째가
// 자기 자신을 센 정원 카운트 때문에 409("정원이 이미 찼습니다")를 띄운다.
const resultActing       = ref(false)
const calcLoading        = ref(false)
const calcMsg            = ref(null)
const downloading        = ref(false)
const downloadingSummary = ref(false)
const expandedRows       = ref({})
const quotaStats         = ref(null)
const autoRecommendActing = ref(false)
const autoRecommendResult = ref(null)
const autoRecommendScope  = ref('')

const selectedTrackId   = ref('')
const allTracksInRound  = ref([])     // 필터와 무관한 전체 트랙 목록 (드롭다운용)
const confirmationStatus = ref(null)  // { classes: [...] } | null

const showExcludeModal   = ref(false)
const excludeTarget      = ref(null)   // ResultRow | null
const excludeReasonDraft = ref('')

const showUndecidedModal = ref(false)
const undecidedList      = ref([])


const subTabs = [
  { key: 'apps',    label: '지원 현황' },
  { key: 'results', label: '결과' },
]

const hasOpenRound = computed(() => rounds.value.some(r => r.status === 'OPEN' || r.status === 'CLOSED'))
// 라운드 목록을 못 받은 동안(첫 로드든 상태 전이 뒤 재조회든)은 진행 중 라운드가 있는지 알 수
// 없다 — rounds 가 비어 hasOpenRound 가 false 로 떨어지므로 그것만 보면 버튼이 열린다(서버는
// 409 로 막지만 화면이 거짓이다). 목록 오류가 있으면 잠근다.
const openRoundLocked = computed(() => hasOpenRound.value || loading.value || !!roundsLoadError.value)

const helpBox = computed(() => {
  if (!selected.value) return null
  const s = selected.value.status
  if (s === 'OPEN') {
    return {
      key: 'rounds-open',
      title: '도움말 — 라운드 진행 중',
      intro: '담임교사들이 지원자를 등록하고 있는 단계입니다.',
      items: [
        '모든 담임의 입력이 끝나면 "종료하기"를 눌러 라운드를 종료하세요.',
        '라운드를 종료하면 담임 입력이 차단되고 모든 지원자의 점수가 자동 계산됩니다.',
        '라운드 종료할 때 기초 데이터가 누락되어 점수 계산을 할 수 없는 학생이 있으면 오류 목록이 표시되고 종료되지 않습니다. 해당 학생의 데이터를 채운 뒤 다시 시도하세요.',
      ],
    }
  }
  if (s === 'CLOSED') {
    if (view.value === 'apps') {
      return {
        key: 'rounds-closed-apps',
        title: '도움말 — 지원 현황 확인',
        intro: '라운드 종료 시 모든 지원자의 점수가 자동 계산되어 있습니다.',
        items: [
          '총점이 비어 있거나("-") 이상하면 "점수 전체 재계산"을 눌러 다시 계산하세요.',
          '종료 후에 기초 데이터를 수정했다면 반드시 "점수 전체 재계산"을 눌러 변경 내용을 반영하세요.',
          '점수 확인이 끝나면 [결과] 탭으로 이동해 추천을 확정하세요.',
        ],
      }
    }
    return {
      key: 'rounds-closed-results',
      title: '도움말 — 추천 확정',
      intro: '순위를 확인하고 추천자를 확정하는 단계입니다.',
      items: [
        '"자동 추천 확정"을 누르면 모든 모집단위에서 순위 순으로 잔여 정원까지 자동 확정됩니다.',
        '동점 등으로 자동 확정하지 못한 곳은 노란색 "수동 확인 필요" 목록에 사유와 함께 표시됩니다. 사유를 확인해 추천할 수 있으면 "추천 확정", 추천하지 않을 학생은 "미선발 처리"로 정리한 뒤 "자동 추천 확정"을 다시 누르면 남은 자리를 이어서 채웁니다.',
        '잘못 확정했으면 "추천 취소"로 되돌릴 수 있습니다.',
        { text: '확정이 모두 끝나면 위의 "마감하기"를 누르세요. 마감은 되돌릴 수 없으며, 마감하면 결과가 담임교사에게 공개됩니다.', warn: true },
        '학과명은 마감 후에도 고칠 수 있습니다 — 점수와 무관한 명단 정보이기 때문입니다. 표에서 학과명을 눌러 수정하세요. 대학·모집단위는 바꿀 수 없습니다.',
      ],
    }
  }
  return {
    key: 'rounds-finalized',
    title: '도움말 — 마감된 라운드',
    intro: '이 라운드는 마감되어 결과가 확정되었고 담임교사에게 공개되었습니다.',
    items: [
      '[결과] 탭에서 "이 라운드 지원자 명단"(지원 학생 전원의 결과)과 "이 라운드 선발 현황"(모집단위별 지원·추천·포기·잔여석)을 엑셀로 내려받을 수 있습니다.',
      { text: '추천 확정 학생이 추천을 포기하면 "포기하기"를 눌러 처리하세요. 포기는 되돌릴 수 없습니다.', warn: true },
      '학생의 지원 포기 등으로 빈자리가 생겨 추가 추천이 필요하면 "+ 라운드 열기"로 다음 차수를 시작하세요.',
    ],
  }
})

const appsByUniv = computed(() => {
  const map = {}
  for (const app of apps.value) {
    const key = app.univ_name
    if (!map[key]) map[key] = []
    map[key].push(app)
  }
  for (const key of Object.keys(map)) {
    map[key].sort((a, b) => {
      if (a.is_enrolled !== b.is_enrolled) return a.is_enrolled ? -1 : 1
      const code = (a.student_code ?? '').localeCompare(b.student_code ?? '')
      if (code !== 0) return code
      return a.track_name.localeCompare(b.track_name, 'ko')
    })
  }
  // 결과 카드와 같은 이유로 키 순서를 여기서 확정한다 — v-for 는 삽입 순서를 쓴다
  return sortGroups(map)
})

function appTotalScore(app) {
  const r = results.value.find(r => r.student_id === app.student_id && r.track_id === app.track_id)
  return r ? formatScore(r.total_score) : '-'
}

const tracksInRound = computed(() => allTracksInRound.value)

const trackQuotaMap = computed(() => buildTrackQuotaMap(quotaStats.value))

// 기본값은 대학 전체 순위다. 옆의 [지원 현황] 탭이 대학별로 묶어 보여주므로(appsByUniv),
// 결과 탭만 모집단위 기준으로 열리면 같은 학생의 순위가 탭마다 달라 보인다.
const rankView = ref('univ')

// 결과 탭이 쓰는 파생값은 전부 buildResultsView 한 곳에서 나온다.
// **rows 에는 라운드 전체를 넘긴다** — 여기서 걸러 넘기면 같은 대학 다른 모집단위의
// 동점 상대가 사라져 표식이 빠진다(F-014). 표시용 필터는 함수 안에서 한다.
// 배선을 함수 안에 넣어 두었으므로 이 규약은 logic/rankResults.test.js 가 행동으로
// 검사한다 — 예전의 소스 정규식 가드보다 확실하다.
const resultsView = computed(() => buildResultsView({
  rows:     results.value,
  trackId:  selectedTrackId.value,
  view:     rankView.value,
  quotaMap: trackQuotaMap.value,
}))

const resultsByView      = computed(() => resultsView.value.groups)
const tieSet             = computed(() => resultsView.value.tieSet)
const univAutoButtonKeys = computed(() => resultsView.value.autoButtonKeys)

// 필터를 바꾸면 펼쳐 둔 행은 접는다(예전에는 재조회가 대신 해 주던 일).
watch(selectedTrackId, () => { expandedRows.value = {} })

function getAreaScore(r, areaId) {
  try {
    const detail = typeof r.score_detail === 'string'
      ? JSON.parse(r.score_detail)
      : r.score_detail
    const v = detail[String(areaId)]
    return v !== undefined ? formatScore(v) : '-'
  } catch {
    return '-'
  }
}

async function loadRounds() {
  roundsLoadError.value = ''
  try {
    rounds.value = await getRounds()
  } catch (e) {
    rounds.value = []
    roundsLoadError.value = e.response?.data ?? e.message ?? '오류가 발생했습니다'
  }
}

function classLabel(c) {
  if (c.grade === 0 && c.class_no === 0) return '졸업생 담당'
  const base = `${c.grade}학년 ${c.class_no}반`
  return c.teacher_name ? `${base} (${c.teacher_name})` : base
}

async function loadConfirmationStatus() {
  if (!selected.value || selected.value.status !== 'OPEN') {
    confirmationStatus.value = null
    return
  }
  try {
    confirmationStatus.value = await getRoundConfirmationStatus(selected.value.id)
  } catch {
    confirmationStatus.value = null
  }
}

async function selectRound(r) {
  selected.value = r
  calcMsg.value = null
  autoRecommendResult.value = null
  autoRecommendScope.value = ''
  confirmationStatus.value = null
  selectedTrackId.value = ''
  allTracksInRound.value = []
  // 이전 라운드의 표를 새 라운드 머리글 아래 남기지 않는다 — 조회가 실패하면
  // 옛 행의 버튼이 옛 라운드에 대해 동작한다
  apps.value = []
  results.value = []
  loadErrors.value = { apps: '', results: '', areas: '' }
  // 실패는 각 로더가 자기 칸에 적는다. allSettled 는 거부를 미처리로 흘리지 않으려는 것이다.
  await Promise.allSettled([loadApps(), loadResults(), loadAreas(), loadConfirmationStatus()])
}

// ── 학과명 인라인 수정 (이슈 #32) ───────────────────────────────
// 지원자 표와 결과 표가 같은 편집기를 쓴다. 두 표의 행 모두
// student_id/track_id/round_id 를 갖고 있어 키가 같다.
// 라운드 상태를 가리지 않는다 — 관리자는 마감 후에도 명단을 관리해야 한다.
const editingDeptKey  = ref(null)
const editingDeptName = ref('')
const savingDept      = ref(false)

function deptKey(row) {
  return `${row.student_id}-${row.track_id}-${row.round_id}`
}

function isEditingDept(row) {
  return editingDeptKey.value === deptKey(row)
}

function startDeptEdit(row) {
  editingDeptKey.value  = deptKey(row)
  editingDeptName.value = row.department_name || ''
}

function cancelDeptEdit() {
  editingDeptKey.value  = null
  editingDeptName.value = ''
}

async function saveDept(row) {
  const name = editingDeptName.value.trim()
  if (!name || savingDept.value) return
  savingDept.value = true
  try {
    try {
      await updateApplicationDepartment(row.student_id, row.track_id, row.round_id, name)
    } catch (e) {
      // 편집기는 열어 둔다 — 입력한 값을 고쳐 다시 저장할 수 있게
      await dialog.alert({ title: '오류', message: e.response?.data || e.message, level: 'error' })
      return
    }
    cancelDeptEdit()
    // 두 표가 같은 값을 보여주므로 함께 되읽는다
    await reloadAfter('학과명 수정', () => Promise.all([loadApps(), loadResults()]))
  } finally {
    savingDept.value = false
  }
}

async function loadApps() {
  // 표를 다시 그리기 전에 편집 상태를 접는다 — 남겨 두면 라운드를 바꿨다
  // 돌아왔을 때 옛 임시값을 든 입력 상자가 다시 열린다
  cancelDeptEdit()
  if (!selected.value) return
  const rid = selected.value.id
  let data
  try {
    data = await getApplications(rid)
  } catch (e) {
    if (selected.value?.id === rid) setLoadError('apps', e)
    throw e
  }
  // 그 사이 다른 라운드를 골랐으면 늦게 온 응답으로 덮어쓰지 않는다
  if (selected.value?.id !== rid) return
  apps.value = data
  setLoadError('apps', null)
}

async function loadResults() {
  if (!selected.value) return
  // 모집단위 필터를 서버에 넘기지 않는다. 대학 순위 보기의 동점 판정은 같은 대학의
  // **다른 모집단위 지원자**까지 봐야 하는데, 서버에서 걸러 받으면 그 상대가 배열에
  // 없어 동점 표식이 사라진다. 전체를 받아 표시 단계에서만 거른다(buildResultsView).
  const rid = selected.value.id
  let data, stats
  try {
    ;[data, stats] = await Promise.all([
      getResults(rid, null),
      getQuotaStats(),
    ])
  } catch (e) {
    if (selected.value?.id === rid) setLoadError('results', e)
    throw e
  }
  // 그 사이 다른 라운드를 골랐으면 늦게 온 응답으로 덮어쓰지 않는다
  if (selected.value?.id !== rid) return
  results.value = data
  setLoadError('results', null)
  quotaStats.value = stats
  const seen = new Set()
  allTracksInRound.value = results.value
    .filter(r => { if (seen.has(r.track_id)) return false; seen.add(r.track_id); return true })
    .map(r => ({ id: r.track_id, univ_name: r.univ_name, track_name: r.track_name }))
    // 카드 순서와 같은 기준으로 세운다 — 드롭다운만 다른 순서면 필터를 찾기 어렵다
    .sort((a, b) =>
      a.univ_name.localeCompare(b.univ_name, 'ko') || a.track_name.localeCompare(b.track_name, 'ko'))
  expandedRows.value = {}
}

// [새로고침] — 실패는 loadResults 가 오류 상자의 '결과' 칸에 적는다.
// 여기서는 거부가 미처리로 새지 않게만 받는다.
async function refreshResults() {
  try {
    await loadResults()
  } catch {
    // loadResults 가 이미 loadErrors.results 에 기록했다
  }
}

function toggleRow(key) {
  const next = { ...expandedRows.value }
  if (next[key]) delete next[key]
  else next[key] = true
  expandedRows.value = next
}

// 전형요소는 라운드와 무관한 전역 목록이지만, 실패는 **선택 라운드의** 오류 상자에 적힌다.
// 그래서 loadApps 와 같은 꼴로 라운드를 잡아 둔다 — 그 사이 다른 라운드를 골랐으면 늦게 온
// 실패를 새 라운드 상자에 "전형요소: …" 로 적지 않고, 늦게 온 성공이 새 라운드의 실패를 지우지 않는다.
async function loadAreas() {
  const rid = selected.value?.id
  let data
  try {
    data = await getAreas()
  } catch (e) {
    if (selected.value?.id === rid) setLoadError('areas', e)
    throw e
  }
  if (selected.value?.id !== rid) return
  areas.value = data
  setLoadError('areas', null)
}

// ── 조작 뒤 재조회 ───────────────────────────────────────────────
// 결과 행 조작·포기·학과명·재계산·자동 추천이 **성공한 뒤의** 재조회는 이 함수를 거친다
// (상태 전이는 아래 reloadAfterTransition). 조작과 재조회를 한 try 에 두면 재조회
// 실패가 "오류"로 떠 조작이 실패한 것처럼 보이고, 관리자가 다시 누르면 감사 로그가 중복되거나
// 정원 마지막 자리에서 409 가 난다(2026-10-07 감사 B-1). 조작 실패의 "오류" 알림은 각
// 핸들러가 띄운다. 이 함수는 던지지 않는다.
// 문구가 [새로고침] 버튼이 아니라 화면 새로 고침을 권하는 이유: 그 버튼은 결과만 다시 받는다
// (refreshResults) — 지원 목록·라운드 목록 재조회 실패는 고치지 못한다.
async function reloadAfter(doneLabel, reload) {
  try {
    await reload()
  } catch (e) {
    await dialog.alert({
      title: `${doneLabel} 완료 — 목록 새로고침 실패`,
      message: '처리는 완료됐지만 목록을 다시 불러오지 못했습니다. 지금 보이는 표는 처리 전 상태일 수 있으니'
        + ` 같은 버튼을 다시 누르지 말고 화면을 새로 고쳐 확인해 주세요.\n${e.response?.data || e.message}`,
    })
  }
}

// 상태 전이(종료·재개·마감) 뒤 — 선택 라운드면 selectRound 로 상세 전부를 다시 받는다.
// 재개는 서버에서 추천·순위·미선발을 지우고(rounds.rs 의 reopen_round), 마감은 [지원 현황] 의
// 추천 칸이 보는 지원 목록을 바꾼다 — 결과만 다시 받으면 옛 표시가 남는다(감사 B-2·B-3).
// loadRounds·selectRound·refreshSidebarRound(AdminView.vue 의 refreshRound)는 실패를 각자
// 화면 자리(라운드 목록 오류, 상세 오류 상자, 사이드바)에 적고 던지지 않는다. 그래서
// reloadAfter 를 거치지 않으며, 사이드바 갱신이 앞 재조회의 실패로 건너뛰어지지 않는다.
// 라운드 목록 재조회가 실패하면(rounds 가 비고 목록 자리에 오류가 보인다) 서버가 돌려줄 라운드
// 행은 모르지만 **전이 자체는 성공했으므로 상태는 확정**이다 — 선택 라운드에 `after`(전이 뒤
// 상태, 재개는 서버가 지우는 closed_at 까지)만 덮어 쓰고 selectRound 로 지원·결과를 다시 받는다.
// 전이 시각(closed_at·finalized_at)은 서버가 정한 값이라 지어내지 않는다 — 목록이 올 때까지 기존
// 값이다(그 줄은 비어 보인다). 목록을 모르는 동안 [+ 라운드 열기] 는 openRoundLocked 가 잠근다.
async function reloadAfterTransition(id, after) {
  await loadRounds()
  if (selected.value?.id === id) {
    const updated = rounds.value.find(r => r.id === id) ?? { ...selected.value, ...after }
    await selectRound(updated)
  }
  await refreshSidebarRound()
}

async function handleOpenRound() {
  if (!(await dialog.confirm({
    title: '라운드 열기',
    message: '새 라운드를 열겠습니까?\n라운드를 열면 담임교사의 지원 입력이 시작됩니다.',
    confirmText: '라운드 열기',
  }))) return
  loading.value = true
  try {
    await openRound()
    await loadRounds()
    const open = rounds.value.find(r => r.status === 'OPEN')
    if (open) await selectRound(open)
    await refreshSidebarRound()
  } catch (e) {
    await dialog.alert({ title: '오류', message: e.response?.data || e.message, level: 'error' })
  } finally {
    loading.value = false
  }
}

async function handleCloseRound(id) {
  if (roundActing.value) return

  // 미확정 학급 조회 — 본문에 섞지 않고 빨간 경고 패널(warnNotice)로 분리한다.
  // 중립적인 안내문에 이어 붙이면 종료 절차 설명의 일부처럼 읽혀 그냥 지나친다.
  const closeMsg = '라운드를 종료하시겠습니까?\n담임교사의 입력이 차단되고, 모든 지원자의 점수가 계산됩니다.\n필요하면 "다시 열기"로 되돌릴 수 있습니다.'
  let closeWarn = ''
  try {
    const status = await getRoundConfirmationStatus(id)
    const unconfirmed = status.classes.filter(c => !c.confirmed)
    if (unconfirmed.length > 0) {
      const labels = unconfirmed.slice(0, 10).map(classLabel)
      const extra = unconfirmed.length > 10 ? `\n외 ${unconfirmed.length - 10}곳` : ''
      closeWarn = `아직 입력을 확정하지 않은 학급이 있습니다:\n${labels.join(', ')}${extra}`
    }
  } catch {
    // 조회 실패도 경고다 — 미확정 학급이 없다는 뜻이 아니라 알 수 없다는 뜻이다
    closeWarn = '확정 현황을 불러오지 못했습니다. 미확정 학급이 있는지 확인할 수 없습니다.'
  }

  if (!(await dialog.confirm({
    title: '라운드 종료',
    message: closeMsg,
    warnNotice: closeWarn,
    confirmText: '종료하기',
    level: 'warn',
  }))) return
  roundActing.value = true
  try {
    try {
      await closeRound(id)
    } catch (e) {
      await dialog.alert({ title: '오류', message: e.response?.data || e.message, level: 'error' })
      return
    }
    await reloadAfterTransition(id, { status: 'CLOSED' })
  } finally {
    roundActing.value = false
  }
}

async function handleReopenRound(id) {
  if (roundActing.value) return
  if (!(await dialog.confirm({
    title: '라운드 다시 열기',
    message: '라운드를 다시 여시겠습니까?\n지금까지 한 추천·미선발 결정이 모두 초기화됩니다.',
    confirmText: '다시 열기',
    level: 'warn',
  }))) return
  roundActing.value = true
  try {
    try {
      await reopenRound(id)
    } catch (e) {
      await dialog.alert({ title: '오류', message: e.response?.data || e.message, level: 'error' })
      return
    }
    // 재개는 서버가 closed_at 을 NULL 로 되돌리고(rounds.rs 의 reopen_round), needs_recalc 는 서버
    // 판정식(rounds.rs 의 needs_recalc_expr)이 CLOSED 에서만 1 이라 OPEN 에서는 0 이다 — 둘 다
    // 서버 식으로 확정되는 값이라 함께 쓴다(옛 값을 들고 가면 "최신이 아닙니다" 경고가 남는다)
    await reloadAfterTransition(id, { status: 'OPEN', closed_at: null, needs_recalc: false })
  } finally {
    roundActing.value = false
  }
}

async function handleFinalizeRound(id) {
  if (roundActing.value) return
  if (!(await dialog.confirm({
    title: '라운드 마감',
    message: '라운드를 마감하시겠습니까?\n추천 확정이 고정되고, 결과가 담임교사에게 공개됩니다.',
    confirmText: '마감하기',
    level: 'danger',
    dangerNotice: '한번 마감된 라운드는 절대로 되돌릴 수 없습니다.',
    finalConfirmText: '마감 확정',
  }))) return
  roundActing.value = true
  try {
    try {
      await finalizeRound(id)
    } catch (e) {
      const d = e.response?.data
      if (d != null && typeof d === 'object' && Array.isArray(d.undecided)) {
        if (d.undecided.length === 0) {
          await dialog.alert({ title: '마감할 수 없습니다', message: d.error ?? '미결정 지원자 오류가 발생했습니다', level: 'error' })
        } else {
          undecidedList.value = d.undecided
          showUndecidedModal.value = true
        }
      } else {
        await dialog.alert({ title: '마감할 수 없습니다', message: finalizeErrMsg(e), level: 'error' })
      }
      return
    }
    // needs_recalc 는 서버 판정식(rounds.rs 의 needs_recalc_expr)이 CLOSED 에서만 1 — FINALIZED 에서는 0
    await reloadAfterTransition(id, { status: 'FINALIZED', needs_recalc: false })
  } finally {
    roundActing.value = false
  }
}

// finalize 422는 JSON 바디 {error, track_violations, univ_violations} — 위반 목록을 사람이 읽을 수 있게 펼친다
function finalizeErrMsg(e) {
  const d = e.response?.data
  if (d != null && typeof d === 'object' && (Array.isArray(d.track_violations) || Array.isArray(d.univ_violations))) {
    const lines = [d.error ?? '정원 초과로 라운드를 확정할 수 없습니다']
    for (const v of d.track_violations ?? []) {
      lines.push(`- ${v.univ_name} ${v.track_name}: 모집단위 정원 ${v.unit_quota}명, 추천 확정 ${v.total_recommended}명`)
    }
    for (const v of d.univ_violations ?? []) {
      lines.push(`- ${v.univ_name} (대학 전체): 정원 ${v.total_quota}명, 추천 확정 ${v.total_recommended}명`)
    }
    return lines.join('\n')
  }
  return typeof d === 'string' ? d : (e.message ?? '오류가 발생했습니다')
}

async function handleCalculate() {
  if (!selected.value) return
  const roundId = selected.value.id
  calcLoading.value = true
  calcMsg.value = null
  try {
    let res
    try {
      res = await calculateScores(roundId)
    } catch (e) {
      // 실패 문구도 원래 라운드 것이다 — 그 사이 다른 라운드를 골랐으면 그 화면에 띄우지 않는다
      if (selected.value?.id === roundId) calcMsg.value = { ok: false, text: e.response?.data || e.message }
      return
    }
    if (selected.value?.id !== roundId) return
    calcMsg.value = { ok: true, text: `점수 재계산 완료: ${res.calculated}건` }
    // 라운드 목록도 다시 받는다 — needs_recalc 가 여기서 오므로, 갱신하지 않으면
    // 재계산 후에도 "재계산 필요" 배지·경고가 남아 UI 가 거짓을 말한다 (F-032).
    // 결과 재조회가 실패해도 위 성공 문구를 덮지 않고, 아래 selected 갱신도 건너뛰지 않는다.
    await reloadAfter('점수 재계산', () => Promise.all([loadResults(), loadRounds()]))
    // 재조회 중에 다른 라운드를 골랐으면 되돌리지 않는다 — 되돌리면 머리글은 원래 라운드인데
    // 표는 다른 라운드의 것(응답 순서에 따라 빈 표)이 된다(runAutoRecommend·loadApps 와 같은 꼴).
    // 라운드 목록 재조회가 실패하면(loadRounds 는 던지지 않고 rounds 를 비운다) fresh 가 없다.
    // 그때도 needs_recalc 는 내린다 — 재계산이 그 라운드 지원 전원의 results.calculated_at 을
    // 재계산 시각으로 덮으므로(scoring.rs 의 run_calculate_scores_on_conn, results 는 FK 로
    // applications 에 묶인다) 서버 판정식(rounds.rs 의 needs_recalc_expr)의 MIN(calculated_at) 이
    // 재계산 시각이 되어, 그 뒤 기초데이터 업로드가 없는 한 0 이다. 재계산 직후 기초데이터가 새로
    // 올라왔다면 서버 값은 1 일 수 있다 — 그 경우의 추천 확정·마감은 서버가 막는다(409/422).
    const fresh = rounds.value.find(r => r.id === roundId)
    if (selected.value?.id === roundId) selected.value = fresh ?? { ...selected.value, needs_recalc: false }
  } finally {
    calcLoading.value = false
  }
}

async function handleAbandon(app) {
  if (!(await dialog.confirm({
    title: '지원 포기 처리',
    message: `${app.name} 학생의 지원을 포기 처리하시겠습니까?`,
    confirmText: '포기 처리',
    level: 'danger',
    dangerNotice: '한 번 포기하면 다시 되돌릴 수 없습니다. 재추천을 희망하면 다음 라운드에서 재지원해야 합니다.',
    finalConfirmText: '포기 확정',
  }))) return
  try {
    await abandonApplication(app.student_id, app.track_id, app.round_id)
  } catch (e) {
    await dialog.alert({ title: '오류', message: e.response?.data || e.message, level: 'error' })
    return
  }
  await reloadAfter('포기 처리', () => Promise.all([loadApps(), loadResults()]))
}

function startExclude(r) {
  excludeTarget.value = r
  excludeReasonDraft.value = ''
  showExcludeModal.value = true
}

async function confirmExclude() {
  if (resultActing.value) return
  const r = excludeTarget.value
  if (!r) return
  const reason = excludeReasonDraft.value.trim()
  if (!reason) return
  resultActing.value = true
  try {
    try {
      await excludeApplication(r.student_id, r.track_id, r.round_id, reason)
    } catch (e) {
      // 모달과 입력한 사유는 남긴다 — 고쳐서 다시 누를 수 있게
      await dialog.alert({ title: '오류', message: e.response?.data || e.message, level: 'error' })
      return
    }
    showExcludeModal.value = false
    await reloadAfter('미선발 처리', loadResults)
  } finally {
    resultActing.value = false
  }
}

async function handleClearExclusion(r) {
  if (resultActing.value) return
  if (!(await dialog.confirm({
    title: '미선발 해제',
    message: `${r.name} 학생의 미선발 처리를 해제하시겠습니까?`,
    confirmText: '해제',
    level: 'warn',
  }))) return
  resultActing.value = true
  try {
    try {
      await clearApplicationExclusion(r.student_id, r.track_id, r.round_id)
    } catch (e) {
      await dialog.alert({ title: '오류', message: e.response?.data || e.message, level: 'error' })
      return
    }
    await reloadAfter('미선발 해제', loadResults)
  } finally {
    resultActing.value = false
  }
}

async function downloadExcel() {
  if (!selected.value) return
  downloading.value = true
  try {
    const res = await exportResultsExcel(selected.value.id)
    const url = URL.createObjectURL(res.data)
    const a = document.createElement('a')
    a.href = url
    a.download = `round_${selected.value.id}_applicants.xlsx`
    a.click()
    URL.revokeObjectURL(url)
  } catch (e) {
    await dialog.alert({ title: '다운로드 실패', message: await blobErrMsg(e), level: 'error' })
  } finally {
    downloading.value = false
  }
}

async function downloadSummary() {
  if (!selected.value) return
  downloadingSummary.value = true
  try {
    const res = await exportRoundSummary(selected.value.id)
    const url = URL.createObjectURL(res.data)
    const a = document.createElement('a')
    a.href = url
    a.download = `round_${selected.value.id}_summary.xlsx`
    a.click()
    URL.revokeObjectURL(url)
  } catch (e) {
    await dialog.alert({ title: '다운로드 실패', message: await blobErrMsg(e), level: 'error' })
  } finally {
    downloadingSummary.value = false
  }
}

const AUTO_RECOMMEND_NOTE =
  '모집단위 정원까지 순위순으로 채운 뒤, 대학 정원이 있으면 대학 전체 순위로 상위까지만 남깁니다.\n'
  + '동점이 정원 경계를 가르는 지점은 자동 확정하지 않고 수동 확인 목록으로 알려드립니다.'

async function handleAutoRecommend() {
  if (!selected.value) return
  if (!(await dialog.confirm({
    title: '자동 추천 확정',
    message: `모든 대학에 대해 추천을 자동 확정할까요?\n${AUTO_RECOMMEND_NOTE}`,
    confirmText: '자동 확정',
  }))) return
  await runAutoRecommend(() => autoRecommend(selected.value.id), '전체 대학')
}

async function handleAutoRecommendUniv(group) {
  if (!selected.value || group.univId == null) return
  if (!(await dialog.confirm({
    title: '이 대학 자동 추천',
    message: `${group.univName}의 모집단위만 자동 확정할까요?\n${AUTO_RECOMMEND_NOTE}`,
    confirmText: '자동 확정',
  }))) return
  await runAutoRecommend(
    () => autoRecommendUniv(selected.value.id, group.univId),
    group.univName,
  )
}

async function runAutoRecommend(call, scopeLabel) {
  // 응답이 오기 전에 다른 라운드를 고르면 그 라운드 화면에 이 결과를 띄우지 않는다 —
  // selectRound 가 패널을 비운 뒤에 덮어쓰게 된다. handleCalculate 와 같은 방식이다.
  const roundId = selected.value?.id
  autoRecommendActing.value = true
  autoRecommendResult.value = null
  autoRecommendScope.value = ''
  try {
    let res
    try {
      res = await call()
    } catch (e) {
      await dialog.alert({ title: '오류', message: e.response?.data || e.message, level: 'error' })
      return
    }
    if (selected.value?.id !== roundId) return
    autoRecommendResult.value = res
    autoRecommendScope.value = scopeLabel
    await reloadAfter('자동 추천 확정', loadResults)
  } finally {
    autoRecommendActing.value = false
  }
}

async function handleRecommend(r) {
  if (resultActing.value) return
  resultActing.value = true
  try {
    try {
      await recommendResult(r.student_id, r.track_id, r.round_id)
    } catch (e) {
      await dialog.alert({ title: '오류', message: e.response?.data || e.message, level: 'error' })
      return
    }
    await reloadAfter('추천 확정', loadResults)
  } finally {
    resultActing.value = false
  }
}

async function handleUnrecommend(r) {
  if (resultActing.value) return
  if (!(await dialog.confirm({
    title: '추천 취소',
    message: `${r.name} 학생의 추천을 취소하시겠습니까?`,
    confirmText: '추천 취소',
    level: 'warn',
  }))) return
  resultActing.value = true
  try {
    try {
      await unrecommendResult(r.student_id, r.track_id, r.round_id)
    } catch (e) {
      await dialog.alert({ title: '오류', message: e.response?.data || e.message, level: 'error' })
      return
    }
    await reloadAfter('추천 취소', loadResults)
  } finally {
    resultActing.value = false
  }
}

onMounted(loadRounds)
</script>

<style scoped>
/* 행 색은 td 가 칠한다 — tr 에 주면 sticky 표에서 리페인트가 누락된다.
   src/docs/13_frontend_pitfalls.md §1 */
.res-row td {
  background-color: var(--row-bg, transparent);
  transition: box-shadow 0.12s ease, background-color 0.12s ease;
}
/* 호버는 배경을 덮어쓰지 않고 위에 겹친다 — 덮으면 추천 확정·미선발·동점 구분이
   마우스를 올린 행에서만 사라진다. 같은 문서 §2 */
.res-row:hover td {
  box-shadow: inset 0 0 0 999px var(--color-row-hover);
}
</style>
