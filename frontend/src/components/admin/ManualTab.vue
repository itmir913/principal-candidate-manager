<template>
  <div class="py-8 px-4 sm:px-10">

    <!-- 페이지 헤더 -->
    <div class="flex items-end justify-between flex-wrap gap-3 mb-5">
      <div>
        <p class="text-base mb-1" style="color: var(--color-ink-muted);">관리자</p>
        <h1 class="text-2xl font-semibold" style="color: var(--color-ink); margin: 0;">매뉴얼</h1>
      </div>
      <a
        href="/manual.html"
        target="_blank"
        rel="noopener noreferrer"
        class="inline-flex items-center gap-1.5 text-base font-medium rounded-lg"
        style="padding: 9px 16px; border: 1px solid var(--color-line); background: var(--color-surface); color: var(--color-ink-soft); text-decoration: none;"
      >
        <component :is="ExternalLink" :size="16" />
        더 자세한 매뉴얼 확인하기
      </a>
    </div>

    <!-- 서브탭 네비게이션 -->
    <div class="flex mb-6 overflow-x-auto" style="border-bottom: 1px solid var(--color-line);">
      <button
        v-for="tab in tabs"
        :key="tab.key"
        class="text-base font-medium transition-colors flex items-center gap-2"
        style="padding: 10px 20px; border: none; background: none; cursor: pointer; border-bottom: 2px solid transparent; margin-bottom: -1px; white-space: nowrap;"
        :style="{
          borderBottomColor: activeTab === tab.key ? 'var(--color-brand)' : 'transparent',
          color: activeTab === tab.key ? 'var(--color-brand)' : 'var(--color-ink-faint)',
          fontWeight: activeTab === tab.key ? '600' : '400',
        }"
        @click="activeTab = tab.key"
      >
        <component :is="tab.icon" :size="16" />
        {{ tab.label }}
      </button>
    </div>

    <!-- ── 전체 흐름 ─────────────────────────────────────────────── -->
    <div v-if="activeTab === 'overview'">
      <p class="text-base mb-6" style="color: var(--color-ink-soft); line-height: 1.7;">
        학교장추천 선발은 크게 <strong>사전 설정 → 라운드 운영 → 선발 완료</strong> 순서로 진행됩니다.
        처음 시스템을 사용할 때는 사전 설정을 먼저 완료해 주세요. 이후 매 선발마다 라운드 운영만 반복하면 됩니다.
        관리자·담임교사의 주요 화면 상단에는 파란색 <strong>도움말</strong> 박스가 표시되어, 현재 화면에서 해야 할 일과 주의사항을
        라운드 상태(없음·진행중·종료·마감)에 맞추어 안내합니다. 제목 줄을 클릭하면 접고 펼 수 있으며, 접은 상태는 브라우저에 기억됩니다.
      </p>

      <div class="rounded-xl mb-5" style="background: var(--color-surface); box-shadow: var(--shadow-panel); overflow: hidden;">
        <div class="px-6 pt-5 pb-5">
          <div class="flex items-center gap-2 mb-3">
            <span class="text-base font-bold" style="color: var(--color-brand-strong); background: var(--color-brand-tint); padding: 3px 12px; border-radius: 6px;">1단계 · 사전 설정</span>
            <span class="text-base" style="color: var(--color-ink-muted);">학교장추천전형 시작 전 최초 1회</span>
          </div>
          <div class="flex flex-wrap gap-3">
            <div
              v-for="step in setupSteps"
              :key="step.num"
              class="flex items-start gap-3 rounded-xl"
              style="padding: 14px 16px; background: var(--color-surface-sunken); border: 1px solid var(--color-line); flex: 1 1 190px;"
            >
              <div
                class="flex items-center justify-center rounded-full flex-shrink-0 font-bold text-base"
                style="width: 28px; height: 28px; background: var(--color-brand-tint); color: var(--color-brand-strong);"
              >{{ step.num }}</div>
              <div>
                <p class="text-base font-semibold" style="color: var(--color-ink); margin: 0;">{{ step.title }}</p>
                <p class="text-base" style="color: var(--color-ink-faint); margin: 4px 0 0; line-height: 1.5;">{{ step.desc }}</p>
              </div>
            </div>
          </div>
        </div>

        <div style="border-bottom: 1px solid var(--color-line-soft);"></div>

        <div class="px-6 pt-5 pb-5">
          <div class="flex items-center gap-2 mb-3">
            <span class="text-base font-bold" style="color: var(--color-violet); background: var(--color-violet-tint); padding: 3px 12px; border-radius: 6px;">2단계 · 라운드 운영</span>
            <span class="text-base" style="color: var(--color-ink-muted);">매 선발마다 반복</span>
          </div>
          <div class="flex flex-wrap gap-3">
            <div
              v-for="step in roundSteps"
              :key="step.num"
              class="flex items-start gap-3 rounded-xl"
              style="padding: 14px 16px; background: var(--color-violet-soft); border: 1px solid var(--color-violet-line); flex: 1 1 170px;"
            >
              <div
                class="flex items-center justify-center rounded-full flex-shrink-0 font-bold text-base"
                style="width: 28px; height: 28px; background: var(--color-violet-tint); color: var(--color-violet);"
              >{{ step.num }}</div>
              <div>
                <p class="text-base font-semibold" style="color: var(--color-ink); margin: 0;">{{ step.title }}</p>
                <p class="text-base" style="color: var(--color-ink-faint); margin: 4px 0 0; line-height: 1.5;">{{ step.desc }}</p>
              </div>
            </div>
          </div>
        </div>
      </div>

      <div class="rounded-xl" style="padding: 18px 22px; background: var(--color-caution-soft); border: 1px solid var(--color-caution-line-strong);">
        <h3 class="text-base font-semibold" style="color: var(--color-caution-ink);">시작 전 꼭 확인하세요</h3>
        <ul class="text-base space-y-2 mt-3" style="color: var(--color-caution-deep); padding-left: 0; list-style: none;">
          <li class="flex items-start gap-2">
            <span>•</span>
            <span><strong>대학·모집단위는 지원 기록이 생기면 삭제할 수 없고, 전형요소는 종료·마감된 라운드가 하나라도 있으면 수정·삭제할 수 없습니다.</strong> 전형요소 설정과 대학 설정을 완전히 마친 뒤 라운드를 여세요.</span>
          </li>
          <li class="flex items-start gap-2">
            <span>•</span>
            <span>라운드 종료 시 모든 지원자의 전형요소 점수가 자동으로 계산되어 순위가 산출됩니다. <strong>기초 데이터가 누락된 지원자가 있으면 점수 계산에 실패하여 라운드를 종료할 수 없습니다.</strong> 종료 전 모든 지원자의 데이터가 입력되었는지 확인하세요.</span>
          </li>
        </ul>
      </div>

      <div class="rounded-xl mt-4" style="padding: 18px 22px; background: var(--color-sky-soft); border: 1px solid var(--color-sky-line);">
        <h3 class="text-base font-semibold" style="color: var(--color-sky-ink);">감사 기록 탭</h3>
        <p class="text-base mt-2" style="color: var(--color-sky-strong); line-height: 1.7;">
          관리자 사이드바의 <strong>감사 기록</strong> 탭에서 추천 확정·라운드 마감·지원 등록·명단 가져오기 등 주요 작업이 누가·언제 수행됐는지 자동으로 기록됩니다.
          담임교사의 행위는 학급(예: 3학년 2반)과 당시 담임명으로 표시됩니다.
          기록은 수정·삭제할 수 없으며, 라운드·작업 종류로 필터링하거나 엑셀로 내려받을 수 있습니다.
        </p>
      </div>

      <div class="rounded-xl mt-4" style="padding: 18px 22px; background: var(--color-sky-soft); border: 1px solid var(--color-sky-line);">
        <h3 class="text-base font-semibold" style="color: var(--color-sky-ink);">데이터 백업</h3>
        <p class="text-base mt-2" style="color: var(--color-sky-strong); line-height: 1.7;">
          이 프로그램은 학교 PC 한 대에만 데이터가 저장되므로, 그 PC에 문제가 생기면 백업 없이는 되살릴 방법이 없습니다.
          사이드바의 <strong>업데이트 & 백업</strong> 탭에서 백업 파일을 내려받을 수 있습니다.
          <strong>라운드를 마감(FINALIZED)한 직후</strong>처럼 중요한 시점마다 백업해 두는 것을 권장합니다.
        </p>
      </div>
    </div>

    <!-- ── 사전 설정 ─────────────────────────────────────────────── -->
    <div v-else-if="activeTab === 'setup'">
      <p class="text-base mb-6" style="color: var(--color-ink-soft); line-height: 1.7;">
        시스템을 처음 사용하거나 새 학년도가 시작되면 아래 순서대로 기초 정보를 설정해 주세요.
        전형요소 설정과 대학 설정은 이후 "전형요소 설정" 탭에서 자세한 방법을 확인할 수 있습니다.
      </p>

      <div class="space-y-4">
        <div
          v-for="item in setupGuides"
          :key="item.step"
          class="rounded-xl"
          style="background: var(--color-surface); box-shadow: var(--shadow-panel); overflow: hidden;"
        >
          <div class="flex items-center gap-4 px-6 py-4" style="border-bottom: 1px solid var(--color-line-soft);">
            <div
              class="flex items-center justify-center rounded-full font-bold text-base flex-shrink-0"
              style="width: 32px; height: 32px; background: var(--color-brand-tint); color: var(--color-brand-strong);"
            >{{ item.step }}</div>
            <div class="flex-1">
              <p class="text-base font-semibold" style="color: var(--color-ink); margin: 0;">{{ item.title }}</p>
              <p class="text-base" style="color: var(--color-ink-muted); margin: 2px 0 0;">{{ item.where }}</p>
            </div>
          </div>
          <div class="px-6 py-5 text-base" style="color: var(--color-ink-soft); line-height: 1.7;">
            {{ item.desc }}
          </div>
          <div v-if="item.note" class="px-6 pb-5">
            <div class="rounded-lg text-base" style="padding: 10px 14px; background: var(--color-success-soft); border: 1px solid var(--color-success-line); color: var(--color-success-ink);">
              {{ item.note }}
            </div>
          </div>
          <div v-if="item.warning" class="px-6 pb-5">
            <div class="rounded-lg text-base" style="padding: 10px 14px; background: var(--color-caution-soft); border: 1px solid var(--color-caution-line-strong); color: var(--color-caution-ink);">
              {{ item.warning }}
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- ── 전형요소 설정 ─────────────────────────────────────────── -->
    <div v-else-if="activeTab === 'areas'">
      <p class="text-base mb-6" style="color: var(--color-ink-soft); line-height: 1.7;">
        전형요소는 각 고등학교가 학교장추천 전형에서 반영하는 평가 항목입니다 (예: 교과 성적, 수상 경력, 봉사 시간 등).
        전형요소마다 계산 유형을 지정하고, 유형에 따라 점수 기준표와 기초 데이터를 업로드하면 점수가 자동으로 계산됩니다.
        수치형 전형요소에는 기준값 단위(선택)를 입력하면 점수표 헤더와 입력 화면에 병기됩니다 (예: 시간, 등급). 직접 입력 전형요소의 단위는 항상 '점'으로 자동 표시됩니다.
        점수 기준을 등록한 뒤 전형요소 상세의 "점수 계산 테스트"에 값을 입력하면 실제 계산될 점수를 저장 없이 즉시 확인할 수 있습니다.
      </p>

      <!-- 계산 유형 -->
      <div class="rounded-xl mb-5" style="background: var(--color-surface); box-shadow: var(--shadow-panel); overflow: hidden;">
        <div class="px-6 py-4" style="border-bottom: 1px solid var(--color-line-soft);">
          <h2 class="text-base font-semibold" style="color: var(--color-ink); margin: 0;">계산 유형</h2>
          <p class="text-base" style="color: var(--color-ink-faint); margin: 4px 0 0;">전형요소를 등록할 때 아래 네 가지 계산 방식 중 하나를 선택합니다.</p>
        </div>
        <div class="px-6 py-5">
          <div class="grid gap-3" style="grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));">
            <div
              v-for="ct in calcTypes"
              :key="ct.key"
              class="rounded-xl text-base"
              style="padding: 14px 16px; background: var(--color-surface-sunken); border: 1px solid var(--color-line);"
            >
              <p class="font-semibold mb-1" style="color: var(--color-ink);">{{ ct.label }}</p>
              <p style="color: var(--color-ink-faint); margin: 0; line-height: 1.6;">{{ ct.desc }}</p>
              <p class="mt-2 text-base" style="color: var(--color-ink-muted);">예) {{ ct.example }}</p>
            </div>
          </div>
        </div>
      </div>

      <!-- 점수 기준표 업로드 -->
      <div class="rounded-xl mb-5" style="background: var(--color-surface); box-shadow: var(--shadow-panel); overflow: hidden;">
        <div class="px-6 py-4" style="border-bottom: 1px solid var(--color-line-soft);">
          <h2 class="text-base font-semibold" style="color: var(--color-ink); margin: 0;">점수 기준표 업로드</h2>
          <p class="text-base" style="color: var(--color-ink-faint); margin: 4px 0 0;">어떤 값에 몇 점을 줄지 정하는 기준표입니다. 수치 범위·범주 전형요소에만 사용하며, 직접 입력 전형요소에는 필요 없습니다.</p>
        </div>
        <div class="px-6 py-5 text-base" style="color: var(--color-ink-soft); line-height: 1.7;">
          <ul class="space-y-2 mb-4" style="padding-left: 0; list-style: none;">
            <li class="flex items-start gap-2">
              <span class="font-bold flex-shrink-0" style="color: var(--color-brand);">①</span>
              <span><strong>전형요소 설정 탭</strong>에서 해당 전형요소를 클릭합니다.</span>
            </li>
            <li class="flex items-start gap-2">
              <span class="font-bold flex-shrink-0" style="color: var(--color-brand);">②</span>
              <span>우측 상단의 <strong>점수 기준</strong> 탭을 클릭하면 양식 예시와 업로드 버튼이 나타납니다.</span>
            </li>
            <li class="flex items-start gap-2">
              <span class="font-bold flex-shrink-0" style="color: var(--color-brand);">③</span>
              <span>양식 예시를 참고하여 엑셀 파일을 작성한 뒤 업로드합니다.</span>
            </li>
          </ul>
          <div class="rounded-lg" style="padding: 10px 14px; background: var(--color-caution-soft); border: 1px solid var(--color-caution-line-strong); color: var(--color-caution-ink);">
            ⚠ 업로드하면 기존 점수 기준표가 전부 교체됩니다.
          </div>
        </div>
      </div>

      <!-- 기초 데이터 업로드 -->
      <div class="rounded-xl mb-5" style="background: var(--color-surface); box-shadow: var(--shadow-panel); overflow: hidden;">
        <div class="px-6 py-4" style="border-bottom: 1px solid var(--color-line-soft);">
          <h2 class="text-base font-semibold" style="color: var(--color-ink); margin: 0;">기초 데이터 업로드</h2>
          <p class="text-base" style="color: var(--color-ink-faint); margin: 4px 0 0;">학생별 실제 데이터(내신 등급, 수상 실적 등)입니다.</p>
        </div>
        <div class="px-6 py-5 text-base" style="color: var(--color-ink-soft); line-height: 1.7;">
          <ul class="space-y-2 mb-4" style="padding-left: 0; list-style: none;">
            <li class="flex items-start gap-2">
              <span class="font-bold flex-shrink-0" style="color: var(--color-brand);">①</span>
              <span><strong>전형요소 설정 탭</strong>에서 해당 전형요소를 클릭합니다.</span>
            </li>
            <li class="flex items-start gap-2">
              <span class="font-bold flex-shrink-0" style="color: var(--color-brand);">②</span>
              <span>우측 상단의 <strong>기초 데이터</strong> 탭을 클릭하면 양식 예시와 업로드 버튼이 나타납니다.</span>
            </li>
            <li class="flex items-start gap-2">
              <span class="font-bold flex-shrink-0" style="color: var(--color-brand);">③</span>
              <span>학생 식별 정보(재학생: 학년·반·번호 / 졸업생: 학생코드)와 해당 항목 값이 포함된 엑셀 파일을 업로드합니다.</span>
            </li>
          </ul>
          <div class="rounded-lg" style="padding: 10px 14px; background: var(--color-success-soft); border: 1px solid var(--color-success-line); color: var(--color-success-ink);">
            ✓ 담임교사 직접 입력 전형요소(담임 입력 허용 체크)는 기초 데이터 업로드가 필요 없습니다. 담임교사가 지원서 등록 시 직접 입력합니다. 대학별 기준 전형요소의 기초 데이터(석차연명부 등)를 업로드하면 대학과 모집단위가 자동으로 생성됩니다.
          </div>
          <div class="rounded-lg mt-3" style="padding: 10px 14px; background: var(--color-success-soft); border: 1px solid var(--color-success-line); color: var(--color-success-ink);">
            ✓ 기초 데이터 탭에서 현재 저장된 데이터를 재학생·졸업생 구분에 따라 내보낼 수 있습니다. 재학생은 학년·반·번호·이름·값, 졸업생은 학생코드·이름·값 형식으로 내려받으며, 내려받은 파일을 수정한 뒤 같은 구분으로 그대로 재업로드할 수 있습니다.
          </div>
        </div>
      </div>

      <!-- 대학별 다른 기준 -->
      <div class="rounded-xl" style="background: var(--color-surface); box-shadow: var(--shadow-panel); overflow: hidden;">
        <div class="px-6 py-4" style="border-bottom: 1px solid var(--color-line-soft);">
          <h2 class="text-base font-semibold" style="color: var(--color-ink); margin: 0;">대학마다 다른 기준 적용하기</h2>
          <p class="text-base" style="color: var(--color-ink-faint); margin: 4px 0 0;">같은 전형요소라도 대학별로 점수 기준이 다를 때 사용합니다.</p>
        </div>
        <div class="px-6 py-5 text-base" style="color: var(--color-ink-soft); line-height: 1.7;">
          <p class="mb-3">전형요소를 등록할 때 점수 기준을 모든 대학에 동일하게 적용할지, 대학·모집단위별로 다르게 적용할지 선택할 수 있습니다(<strong>데이터 조회 기준</strong>).</p>
          <div class="grid gap-3" style="grid-template-columns: 1fr 1fr;">
            <div class="rounded-xl" style="padding: 14px 16px; background: var(--color-surface-sunken); border: 1px solid var(--color-line);">
              <p class="text-base font-semibold mb-1" style="color: var(--color-ink);">공통 기준</p>
              <p class="text-base" style="color: var(--color-ink-faint); margin: 0; line-height: 1.6;">모든 대학에 동일한 점수 기준표를 적용합니다.</p>
            </div>
            <div class="rounded-xl" style="padding: 14px 16px; background: var(--color-surface-sunken); border: 1px solid var(--color-line);">
              <p class="text-base font-semibold mb-1" style="color: var(--color-ink);">대학별 기준</p>
              <p class="text-base" style="color: var(--color-ink-faint); margin: 0; line-height: 1.6;">대학·모집단위마다 다른 점수 기준을 적용합니다. 점수 기준표에 대학명과 모집단위명을 함께 입력합니다.</p>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- ── 라운드 운영 ─────────────────────────────────────────── -->
    <div v-else-if="activeTab === 'rounds'">
      <p class="text-base mb-6" style="color: var(--color-ink-soft); line-height: 1.7;">
        라운드는 1회 학교장추천 선발의 단위입니다. 아래 순서대로 진행하면 됩니다.
      </p>

      <div class="space-y-4">
        <div
          v-for="step in roundGuides"
          :key="step.id"
          class="rounded-xl"
          style="background: var(--color-surface); box-shadow: var(--shadow-panel); overflow: hidden;"
        >
          <div class="flex items-center gap-3 px-6 py-4" style="border-bottom: 1px solid var(--color-line-soft);">
            <span
              class="text-base font-bold flex-shrink-0"
              style="padding: 3px 12px; border-radius: 999px;"
              :style="step.badgeStyle"
            >{{ step.badgeLabel }}</span>
            <h2 class="text-base font-semibold" style="color: var(--color-ink); margin: 0;">{{ step.title }}</h2>
          </div>
          <div class="px-6 py-5 text-base" style="color: var(--color-ink-soft); line-height: 1.7;">
            <p class="mb-3">{{ step.desc }}</p>
            <ul v-if="step.items" class="space-y-2" style="padding-left: 0; list-style: none; margin: 0;">
              <li v-for="(item, i) in step.items" :key="i" class="flex items-start gap-2">
                <span class="flex-shrink-0" style="color: var(--color-violet);">•</span>
                <span>{{ item }}</span>
              </li>
            </ul>
          </div>
          <div v-if="step.note" class="px-6 pb-5">
            <div class="rounded-lg text-base" style="padding: 10px 14px; background: var(--color-success-soft); border: 1px solid var(--color-success-line); color: var(--color-success-ink);">
              {{ step.note }}
            </div>
          </div>
          <div v-if="step.warning" class="px-6 pb-5">
            <div class="rounded-lg text-base" style="padding: 10px 14px; background: var(--color-caution-soft); border: 1px solid var(--color-caution-line-strong); color: var(--color-caution-ink);">
              {{ step.warning }}
            </div>
          </div>
        </div>
      </div>
    </div>

  </div>
</template>

<script setup>
import { ref } from 'vue'
import { ExternalLink, LayoutList, Settings2, SlidersHorizontal, Trophy } from 'lucide-vue-next'

const activeTab = ref('overview')

const tabs = [
  { key: 'overview', label: '전체 흐름',     icon: LayoutList        },
  { key: 'setup',    label: '사전 설정',     icon: Settings2         },
  { key: 'areas',    label: '전형요소 설정', icon: SlidersHorizontal },
  { key: 'rounds',   label: '라운드 운영',   icon: Trophy            },
]

const setupSteps = [
  { num: 1, title: '학급 데이터 불러오기',  desc: '학급·담임 정보를 업로드합니다. 담임교사 계정이 자동으로 생성됩니다.' },
  { num: 2, title: '학생 데이터 불러오기',  desc: '재학생·졸업생 학적 명렬표를 각각 업로드합니다.' },
  { num: 3, title: '전형요소 설정',         desc: '평가 항목(전형요소)을 등록하고 점수 기준표와 기초 데이터를 업로드합니다.' },
  { num: 4, title: '대학 설정',             desc: '지원 가능한 대학·모집단위와 모집 정원을 입력합니다.' },
  { num: 5, title: '프로그램 제목 (선택)',  desc: '학교 이름이나 전형 구분을 지정합니다. 프로그램을 두 개 운영할 때 서로 구분됩니다.' },
  { num: 6, title: '두 프로그램 운영 (선택)', desc: '인원 제한이 있는 대학과 없는 대학을 포트를 나눠 각각 운영합니다.' },
]

const roundSteps = [
  { num: 1, title: '라운드 열기 (관리자)',   desc: '담임교사가 지원자를 등록할 수 있도록 새로운 라운드를 열어 접수를 시작합니다.' },
  { num: 2, title: '지원 접수 (담임교사)',     desc: '담임교사가 지원 희망 학생의 지원서와 전형요소 데이터를 입력합니다.' },
  { num: 3, title: '라운드 종료 (관리자)',   desc: '접수를 마감합니다. 종료와 동시에 모든 지원자의 점수와 순위가 자동으로 계산됩니다.' },
  { num: 4, title: '추천 확정 (관리자)',     desc: '자동 계산된 순위를 검토하고 대학별 추천자를 확정합니다. 대학 전체 순위와 모집단위별 순위를 전환해 볼 수 있습니다.' },
  { num: 5, title: '라운드 마감 (관리자)',         desc: '추천 확정이 완료되면 라운드를 최종 마감합니다. 마감 후에는 학과명 외에는 변경할 수 없습니다.' },
]

const setupGuides = [
  {
    step: 1,
    title: '학급 데이터 가져오기',
    where: '학급 관리 탭',
    desc: '학급 관리 탭에서 학급 정보를 업로드합니다. 업로드하면 담임교사 계정이 자동으로 생성되며, 담임교사는 해당 계정으로 시스템에 접속할 수 있습니다.',
    note: '✓ 학년도 초에 한 번만 불러오면 됩니다. 학급 구성이 바뀌면 다시 업로드해 주세요.',
    warning: null,
  },
  {
    step: 2,
    title: '학생 데이터 가져오기',
    where: '학생 관리 탭',
    desc: '학생 관리 탭에서 양식을 다운로드합니다. 재학생과 졸업생 양식이 구분되어 있으며, 각각 데이터를 입력하여 업로드합니다.',
    note: '✓ 가져오기는 추가·업데이트 방식으로 동작합니다. 파일에 없는 기존 학생은 삭제되지 않으며, 같은 식별자(재학생: 학년·반·번호 / 졸업생: 학생코드)가 이미 있으면 이름 등 정보가 업데이트됩니다.',
    warning: null,
  },
  {
    step: 3,
    title: '전형요소 설정',
    where: '전형요소 설정 탭',
    desc: '각 고등학교의 학교장추천전형 선발기준 평가 항목(내신, 수상, 봉사 등)을 등록합니다. 전형요소마다 점수 계산 방식을 지정하고, 유형에 따라 점수 기준표와 기초 데이터를 업로드합니다. 점수 기준 등록 후 "점수 계산 테스트"로 산출 결과를 즉시 확인할 수 있습니다. 자세한 방법은 "전형요소 설정" 탭을 참고하세요.',
    note: '✓ 대학별 기준 전형요소(예: 환산내신등급)의 기초 데이터로 대학·모집단위별 석차연명부를 업로드하면 대학명과 모집단위명이 자동으로 생성됩니다. 이후 대학 설정 탭에서 정원과 배점만 입력하면 됩니다.',
    warning: '⚠ 종료되거나 마감된 라운드가 하나라도 있으면 전형요소 이름·점수 기준표를 수정할 수 없습니다. 라운드를 열기 전에 반드시 전형요소 설정을 완료해 주세요.',
  },
  {
    step: 4,
    title: '대학 설정',
    where: '대학 설정 탭',
    desc: '전형요소 기초 데이터 업로드로 자동 생성된 대학·모집단위를 확인합니다. 대학마다 카드 한 장에 정원·추천인원·잔여인원과 모집단위 목록이 함께 표시됩니다. 대학별 전체 정원과 재학생 우선 여부를 설정하고, 각 모집단위의 정원 및 전형요소별 배점을 입력합니다.',
    note: '✓ 대학이 많으면 화면 위쪽 검색칸에 대학명이나 모집단위명을 넣어 좁힐 수 있습니다. 모집단위를 직접 추가할 수도 있지만, 석차연명부 업로드 시 자동 생성되므로 권장하지 않습니다.',
    warning: '⚠ 대학·모집단위별 정원을 정확하게 입력해야 합니다. 추천 확정 시 정원을 기준으로 추천 가능 인원을 결정하며, 추천 포기자가 발생했을 때 추가 추천 여부도 이 값에 따릅니다.',
  },
  {
    step: 5,
    title: '프로그램 제목 (선택)',
    where: '설정 탭',
    desc: '프로그램 제목과 설명을 지정합니다. 지정하면 로그인 화면·사이드바·브라우저 탭과 담임교사 화면에 표시됩니다. 지정하지 않으면 기본 문구가 그대로 표시되므로 건너뛰어도 됩니다.',
    note: '✓ 인원 제한이 있는 전형과 없는 전형을 각각 다른 프로그램으로 운영할 때 특히 유용합니다. 제목에 학교 이름, 설명에 전형 구분(예: "인원 제한 없는 대학")을 넣으면 담임교사도 어느 프로그램에 접속했는지 알 수 있습니다.',
    warning: '⚠ 작업 표시줄 아이콘에 표시되는 이름은 프로그램을 다시 시작한 뒤에 바뀝니다. 화면의 제목은 저장 즉시 반영됩니다.',
  },
  {
    step: 6,
    title: '두 프로그램 동시 운영 (선택)',
    where: 'pcm/config.json',
    desc: '인원 제한이 있는 대학과 없는 대학은 관리 방식이 달라, 한 프로그램에 섞으면 전형요소 설정이 서로 발목을 잡습니다. 프로그램을 서로 다른 폴더에 두 벌 설치하고 각 폴더의 pcm/config.json 에서 "port" 를 다르게 지정하면(예: 8080 / 8081) 두 개를 동시에 운영할 수 있습니다. 포트가 같으면 나중에 켠 쪽이 시작하지 못합니다.',
    note: '✓ 운영 예시 — 인원 제한이 있는 대학(8080)은 전형요소를 모두 등록해 순위가 정확하게 나오도록 하고, 인원 제한이 없는 대학(8081)은 대학·모집단위와 내신 정도만 설정합니다. 정원 경쟁이 없어 세부 전형요소가 필요 없으므로, 담임교사는 학생이 어느 대학에 지원하는지만 입력하면 됩니다.',
    warning: '⚠ 두 프로그램은 각자의 pcm 폴더에 데이터를 따로 저장합니다. 담임교사가 어느 쪽에 접속했는지 헷갈리지 않도록 설정 탭에서 제목과 설명을 다르게 지정하십시오. 백업도 두 폴더를 각각 받아야 합니다.',
  },
]

const calcTypes = [
  {
    key: 'upper',
    label: '수치 범위 — 이상/이하',
    desc: '숫자 값이 특정 기준 이상(또는 이하)일 때 해당 점수를 부여합니다.',
    example: '내신 1등급 이상 → 100점, 2등급 이상 → 90점',
  },
  {
    key: 'exact',
    label: '수치 범위 — 정확히 일치',
    desc: '입력값과 정확히 일치하는 기준값에 해당하는 점수를 부여합니다.',
    example: '수상 횟수 3회 → 30점, 2회 → 20점',
  },
  {
    key: 'category',
    label: '범주 (문자)',
    desc: '문자로 된 항목 값에 따라 점수를 부여합니다. 수상 등급, 자격증 종류 등에 적합합니다.',
    example: '금상 → 100점, 은상 → 80점, 동상 → 60점',
  },
  {
    key: 'manual',
    label: '직접 입력',
    desc: '담임교사 또는 관리자가 점수를 직접 입력합니다. 점수 기준표가 필요 없습니다.',
    example: '면접 점수, 교사 추천 점수 등',
  },
]

const roundGuides = [
  {
    id: 'open',
    badgeLabel: '진행중',
    badgeStyle: { background: 'var(--color-success-tint)', color: 'var(--color-success-strong)' },
    title: '라운드 열기 — 관리자',
    desc: '라운드를 열면 담임교사가 지원자를 등록하고 데이터를 입력할 수 있는 상태가 됩니다.',
    items: [
      '관리자는 라운드 관리 탭에서 "라운드 열기" 버튼을 클릭합니다. 확인 대화상자가 표시되며, 확인을 누르면 라운드가 생성됩니다.',
      '동시에 진행할 수 있는 라운드는 하나입니다.',
      '라운드를 연 뒤 담임교사에게 시스템 서버 주소와 학급 관리에서 생성한 계정·비밀번호를 안내하세요.',
    ],
    note: null,
    warning: null,
  },
  {
    id: 'application',
    badgeLabel: '지원 접수 중',
    badgeStyle: { background: 'var(--color-sky-tint)', color: 'var(--color-sky-strong)' },
    title: '담임교사 지원 접수 — 담임교사',
    desc: '담임교사는 시스템에 로그인하여 지원 희망 학생의 지원서를 등록합니다.',
    items: [
      '담임교사는 관리자에게 전달받은 계정으로 로그인합니다.',
      '지원자 정보와 전형요소 데이터를 입력하면 점수 미리보기를 확인할 수 있습니다.',
      '담임교사가 직접 입력하는 전형요소는 지원서 등록 화면에서 함께 입력합니다.',
      '등록된 지원을 클릭하면 상세 정보를 확인하고 수정하거나 취소할 수 있습니다. 수정 화면에서 대학·모집단위를 변경하는 것도 가능합니다.',
      '모든 입력이 완료되면 화면 오른쪽 상단의 "입력 완료 확정" 버튼을 클릭하여 완료를 알립니다. 확정 후 지원을 추가·삭제하면 확정이 자동으로 취소됩니다.',
      '관리자는 언제든지 지원 현황을 라운드 관리 탭에서 확인할 수 있습니다.',
      '졸업생은 관리자가 졸업생 학급 계정으로 로그인하여 지원자를 등록합니다.',
    ],
    warning: null,
  },
  {
    id: 'close',
    badgeLabel: '종료',
    badgeStyle: { background: 'var(--color-brand-tint)', color: 'var(--color-brand-strong)' },
    title: '라운드 종료 — 관리자',
    desc: '지원 접수가 끝나면 라운드를 종료합니다. 종료와 동시에 모든 지원자의 점수와 순위가 자동으로 계산됩니다.',
    items: [
      '관리자는 라운드 관리 탭에서 "종료하기" 버튼을 클릭합니다.',
      '"종료하기" 버튼을 누르기 전, 학급별 입력 확정 현황이 표시됩니다. 미확정 학급이 있어도 종료는 가능하지만, 미확정 학급에서 입력이 완전히 끝났는지 반드시 담임교사와 확인하세요.',
      '기초 데이터가 누락된 지원자가 있으면 종료가 거부됩니다. 해당 데이터를 입력한 뒤 다시 종료해 주세요.',
    ],
    note: '✓ 점수 계산 중 오류가 발생하면 라운드가 자동으로 "진행중" 상태로 되돌아갑니다. 오류 내용을 확인하고 데이터를 수정한 뒤 다시 종료하면 됩니다. 종료 후에도 담임교사의 추가 입력이 필요하면 "다시 열기" 버튼으로 다시 진행중 상태로 전환할 수 있습니다.',
    warning: null,
  },
  {
    id: 'recommend',
    badgeLabel: '추천 확정 중',
    badgeStyle: { background: 'var(--color-violet-tint)', color: 'var(--color-violet)' },
    title: '결과 확인 및 추천 확정 — 관리자',
    desc: '자동 계산된 순위를 바탕으로 추천자를 확정합니다.',
    items: [
      '라운드 상세에서 대학·모집단위별 점수 순위를 확인합니다. 상단 토글로 "모집단위별 순위"와 "대학 전체 순위" 보기를 전환할 수 있습니다.',
      '결과 탭의 "자동 추천 확정" 버튼을 누르면 두 단계로 추천을 일괄 확정합니다. 1단계로 모집단위 순위순으로 모집단위 잔여 정원까지 채우고, 2단계로 대학 전체 정원이 있으면 모집단위별 순서를 유지한 채 대학 전체 순위로 인원을 줄입니다. 정원이 무제한이면 해당 단계의 컷이 걸리지 않습니다. 버튼을 다시 눌러도 이미 확정된 추천은 유지됩니다.',
      '2단계에서는 각 모집단위의 다음 차례 지원자끼리만 대학 전체 순위로 겨룹니다. 따라서 같은 모집단위 안에서 순위가 낮은 지원자가 높은 지원자를 앞질러 추천되는 일은 없습니다. 대학 전체 순위가 높아도 같은 모집단위의 상위 지원자에게 자리가 먼저 가면 이번 라운드에는 추천되지 않습니다.',
      '순위만으로 추천 대상을 정할 수 없는 지점에서는 자동 확정을 멈추고, 그 지점을 "수동 확인 필요" 목록에 사유(순위·잔여석·경합 인원 등)와 함께 안내합니다. 대표적인 경우는 모집단위 안의 동점이 정원 경계를 가르는 경우(잔여석보다 동점 인원이 많을 때)이고, 대학 전체 순위의 동점이나, 여러 모집단위 지원자가 같은 대학 전체 순위에 있어 누구를 먼저 추천하느냐에 따라 결과가 달라지는 경우에도 멈출 수 있습니다. 모집단위 정원이 동점 그룹 사이에 정확히 떨어지면 그 동점 때문에 모집단위 항목이 생기지는 않습니다(대학 전체 정원 단계의 판단은 이와 따로 이루어집니다).',
      '대학 전체 정원이 있는 대학에서 모집단위 동점이 정리되지 않으면, 대학 전체 정원 컷도 그 동점의 차례에서 멈춥니다. 그래서 목록에는 모집단위 이름 대신 "(대학 전체)"로 표시되는 대학 단위 항목이 나올 수 있습니다. 모집단위 항목에 "아직 이 동점의 차례가 오지 않았습니다"라고 적혀 있으면 같은 대학의 대학 전체 항목을 먼저 확인하십시오.',
      '사유를 확인해 추천할 학생은 "추천 확정", 추천하지 않을 학생은 "미선발 처리"로 정리한 뒤 "자동 추천 확정"을 다시 누르면 남은 자리를 이어서 채웁니다. 멈출 지점이 또 있으면 거기서 다시 멈춥니다.',
      '대학 그룹 머리글의 "(대학명) 전체 자동 추천" 버튼(예: "가나대학교 전체 자동 추천")을 쓰면 그 대학만 같은 방식으로 처리할 수 있습니다. 누르면 "이 대학 자동 추천" 확인창이 뜹니다.',
      '동점자가 정원을 초과하는 경우 관리자가 직접 선택해야 합니다. 시스템은 동점 중 일부만 고르지 않으므로, 학생별 "추천 확정" 버튼으로 직접 처리합니다(모집단위 정원·대학 전체 정원을 초과하면 거부됩니다).',
      '학생별 "추천 확정"도 모집단위 순위를 건너뛸 수 없습니다. 같은 모집단위에 아직 추천되지 않은 상위 순위 지원자가 있으면 거부됩니다. 단 동점자끼리는 서로 막지 않으며(관리자 선택 보장), 상위 지원자가 이미 추천됐거나 미선발 처리된 경우에도 막지 않습니다.',
      '결격·서류 미비 또는 정원에 들지 못한 지원자는 해당 학생의 행에서 "미선발 처리" 버튼을 누르고 사유를 입력하십시오. 라운드를 마감하려면 선발되지 않은 모든 지원자에 대해 미선발 처리가 완료되어야 합니다. 미선발 처리된 지원자는 자동 추천 후보와 수동 추천 순서 가드에서 모두 빠지므로 다음 순위 지원자를 바로 추천할 수 있습니다. "미선발 해제"로 언제든 되돌릴 수 있습니다. 포기(다음 항목 참고)와 달리 정원 집계에는 영향을 주지 않습니다.',
      '라운드가 종료(CLOSED)된 동안에는 순위의 기준이 되는 설정을 바꿀 수 없습니다 — 재학생 우선 설정(대학·모집단위)과 학생의 재학/졸업 구분이 그렇습니다. 저장된 순위가 종료 시점 기준으로 계산된 값이기 때문입니다. 바꾸려면 라운드를 다시 열고 고친 뒤 다시 종료하십시오(종료 시 순위가 재계산됩니다). 정원 변경은 종료 중에도 가능합니다.',
      '대학에 재학생 우선을 설정하면 그 대학 전체 순위에서 점수와 무관하게 재학생이 졸업생보다 먼저 순위가 매겨집니다. 전체 정원 내에서 재학생이 먼저 채워지고, 남은 자리에 졸업생이 배정됩니다.',
      '모집단위에만 재학생 우선을 설정하면 그 모집단위 안에서 재학생이 먼저 추천되며, 대학 전체 정원으로 인원을 줄일 때도 그 모집단위 내부 순서는 유지됩니다. 다른 모집단위 지원자와의 비교는 대학 설정을 따릅니다.',
    ],
    note: '✓ "미선발"과 "포기"는 다릅니다. 미선발 처리는 라운드가 종료(CLOSED)된 동안 관리자가 명시적으로 선발하지 않기로 결정하는 것으로, 사유를 반드시 기록하며 정원 집계에 영향을 주지 않습니다(결격·서류 미비·정원 미달 등 구체적 사유는 기록된 사유 텍스트로 구분합니다). 포기는 마감(FINALIZED) 후 추천된 학생이 진학을 철회하는 것으로, 다음 라운드에 자리가 반환되며 되돌릴 수 없습니다. 라운드를 다시 열면 확정된 추천이 전부 초기화되므로, 결격자 한 명 때문에 라운드를 다시 열지 말고 미선발 처리 기능을 사용하십시오.',
    warning: null,
  },
  {
    id: 'finalized',
    badgeLabel: '마감',
    badgeStyle: { background: 'var(--color-surface-muted)', color: 'var(--color-ink-soft)' },
    title: '라운드 마감 — 관리자',
    desc: '추천 확정이 모두 끝나면 라운드를 최종 마감합니다. 마감 후에는 학과명 외에는 변경할 수 없습니다.',
    items: [
      '라운드를 마감하려면 모든 지원자에 대해 추천 확정 또는 미선발 처리가 끝나 있어야 합니다. 결정되지 않은 지원자가 한 명이라도 남아 있으면 마감할 수 없으며, 해당 명단이 표시됩니다. 정원 초과로 마감이 막히는 경우에도 오류 내용이 표시됩니다.',
      '"마감하기" 버튼을 클릭하여 라운드를 완료 상태로 전환합니다.',
      '결과 내보내기를 통해 전체 결과를 엑셀 파일로 저장할 수 있습니다.',
      '마감하면 담임교사의 [라운드 결과] 화면에 우리 반 학생의 순위·총점·추천 여부가 공개됩니다. 담임교사는 그 화면에서 "이 라운드 CSV"·"전체 결과 CSV" 버튼으로 학생 1명당 1행짜리 요약 파일을 내려받아 문자 일괄발송에 쓸 수 있습니다.',
      '학과명은 예외로 마감 후에도 고칠 수 있습니다. 점수 산출에 쓰이지 않고 명단 관리용이기 때문입니다. [라운드] 탭의 지원자·결과 표에서 학과명을 눌러 수정하세요. 담임교사는 [라운드 결과] 화면에서 최종 마감된 라운드에 한해 자기 반 학생의 학과명을 고칠 수 있습니다(마감 처리 중인 라운드는 관리자만 가능). 수정 내역은 감사 기록에 전후 값이 남습니다. 대학·모집단위는 마감 후 바꿀 수 없습니다.',
    ],
    note: '✓ 마감된 라운드의 데이터는 삭제되지 않으며 언제든지 다시 조회할 수 있습니다. 담임교사 화면에서 초록색 행은 추천 확정, 붉은색 행은 미선발 또는 추천 포기입니다.',
    warning: null,
  },
]
</script>


