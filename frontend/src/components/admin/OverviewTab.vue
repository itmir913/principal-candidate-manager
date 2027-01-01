<template>
  <!-- 좌우 여백은 다른 탭과 같은 반응형 스케일을 쓴다. 인라인 `padding: 2rem 2.5rem` 은
       모든 폭에서 40px 고정이라 모바일에서 이 화면만 더 안쪽으로 들어가 있었다.
       `py-8 px-4 sm:px-10` = 세로 32px, 좌우 16px(모바일)/40px(sm 이상). -->
  <div class="py-8 px-4 sm:px-10">

    <!-- 페이지 헤더 -->
    <div class="mb-6">
      <p class="text-base mb-1" style="color: var(--color-ink-muted);">관리자</p>
      <h1 class="text-2xl font-semibold" style="color: var(--color-ink); margin: 0;">개요</h1>
    </div>

    <!-- 로딩 -->
    <div v-if="loading" class="text-base text-center" style="padding: 60px 0; color: var(--color-ink-muted);">
      불러오는 중…
    </div>

    <!-- 오류 -->
    <div v-else-if="error" class="rounded-xl text-base"
      style="padding: 16px 20px; background: var(--color-danger-soft); color: var(--color-danger);">
      {{ error }}
    </div>

    <!-- 본문 -->
    <div v-else-if="data" class="flex flex-col gap-4">

      <!-- ① 앱 정보 — 제목·설명과 제작자·버전이 한 장에 들어 있다.
           아직 제목을 지정하지 않았으면 아래에 안내를 띄운다. 담임 화면에는 넣지 않는다
           (고칠 수 있는 사람이 아니라 알려도 할 수 있는 게 없다). -->
      <ProductInfoCard :version="data.version" />
      <div
        v-if="appInfo.loaded && !appInfo.configured"
        class="rounded-xl flex items-center gap-3 flex-wrap"
        style="padding: 16px 24px; background: var(--color-surface); box-shadow: var(--shadow-panel);"
      >
        <div>
          <p class="text-base font-semibold" style="color: var(--color-ink-soft); margin: 0;">프로그램 제목이 지정되지 않았습니다</p>
          <p class="text-base" style="color: var(--color-ink-muted); margin: 2px 0 0;">
            학교 이름이나 전형 구분을 넣으면 로그인 화면과 담임 화면에 표시됩니다.
            프로그램을 두 개 운영할 때 서로 구분됩니다.
          </p>
        </div>
        <button
            class="flex items-center gap-1 text-base font-medium rounded-lg ml-auto flex-shrink-0"
            style="padding: 7px 14px; border: none; background: var(--color-brand); color: var(--color-ink-invert); cursor: pointer;"
            @click="setActiveTab('settings')"
        >설정하러 가기 <ArrowRight :size="15" /></button>
      </div>

      <!-- ③ 서버 접속 정보 -->
      <div class="rounded-xl" style="padding: 20px 24px; background: var(--color-surface); box-shadow: var(--shadow-panel);">
        <SectionLabel title="서버 접속 정보" />
        <div class="grid grid-cols-1 lg:grid-cols-[1fr_auto] gap-2">
          <div class="rounded-lg font-mono text-base select-all"
            style="padding: 10px 16px; background: var(--color-surface-sunken); border: 1px solid var(--color-line); color: var(--color-ink); min-width: 0; overflow-x: auto; white-space: nowrap;">
            http://{{ data.server_addr }}
          </div>
          <button
            @click="handleCopy"
            class="flex items-center justify-center gap-1.5 text-base font-semibold rounded-lg transition-colors"
            style="padding: 10px 20px; border: none; cursor: pointer; white-space: nowrap;"
            :style="copied
              ? { background: 'var(--color-success)', color: 'var(--color-ink-invert)' }
              : { background: 'var(--color-brand)', color: 'var(--color-ink-invert)' }"
          >
            <Check v-if="copied" :size="16" />
            <Copy v-else :size="16" />
            {{ copied ? '복사됨' : '복사' }}
          </button>
        </div>
        <p class="text-base mt-2" style="color: var(--color-ink-muted);">
          교사들이 이 주소로 접속합니다. 같은 네트워크에 연결되어 있어야 합니다.
        </p>
      </div>

      <!-- 라운드 시작 전 준비 체크리스트 -->
      <div v-if="!data.round && checklist" class="rounded-xl"
           style="padding: 20px 24px; background: var(--color-surface); box-shadow: var(--shadow-panel);">
        <SectionLabel title="첫 번째 라운드 시작 전 준비 체크리스트" />

        <div class="flex flex-col gap-2">
          <div
              v-for="item in checklist"
              :key="item.key"
              class="flex items-center gap-3 rounded-lg flex-wrap"
              style="padding: 12px 16px;"
              :style="{ background: item.count > 0 ? 'var(--color-success-soft)' : 'var(--color-danger-soft)' }"
          >
            <CheckCircle2 v-if="item.count > 0" :size="20" style="color: var(--color-success);" class="flex-shrink-0" />
            <XCircle v-else :size="20" style="color: var(--color-danger);" class="flex-shrink-0" />
            <div class="min-w-0">
              <p class="text-base font-semibold" style="margin: 0;"
                 :style="{ color: item.count > 0 ? 'var(--color-success-strong)' : 'var(--color-danger-deep)' }">
                {{ item.label }}
                <span class="font-normal">— {{ item.count > 0 ? `${item.count}${item.unit} 등록됨` : '아직 등록되지 않음' }}</span>
              </p>
              <p class="text-base" style="margin: 2px 0 0; color: var(--color-ink-muted);">{{ item.desc }}</p>
            </div>
            <button
                v-if="item.count === 0"
                class="flex items-center gap-1 text-base font-medium rounded-lg ml-auto flex-shrink-0"
                style="padding: 7px 14px; border: none; background: var(--color-brand); color: var(--color-ink-invert); cursor: pointer;"
                @click="setActiveTab(item.tab)"
            >설정하러 가기 <ArrowRight :size="15" /></button>
            <button
                v-else
                class="flex items-center gap-1 text-base rounded-lg ml-auto flex-shrink-0"
                style="padding: 7px 14px; border: 1px solid var(--color-line); background: var(--color-surface); color: var(--color-ink-faint); cursor: pointer;"
                @click="setActiveTab(item.tab)"
            >보기 <ArrowRight :size="15" /></button>
          </div>
        </div>

        <!-- 전부 완료 시 -->
        <div v-if="allReady" class="flex items-center gap-3 rounded-lg mt-3 flex-wrap"
             style="padding: 12px 16px; background: var(--color-brand-soft); border: 1px solid var(--color-brand-line);">
          <p class="text-base font-semibold" style="margin: 0; color: var(--color-brand-strong);">
            모든 준비가 끝났습니다. 이제 첫 번째 라운드를 열어 담임교사의 입력을 시작할 수 있습니다.
          </p>
          <button
              class="flex items-center gap-1 text-base font-semibold rounded-lg ml-auto flex-shrink-0"
              style="padding: 7px 14px; border: none; background: var(--color-brand); color: var(--color-ink-invert); cursor: pointer;"
              @click="setActiveTab('rounds')"
          >라운드 관리로 이동 <ArrowRight :size="15" /></button>
        </div>
      </div>

      <HelpBox
          v-if="helpBox"
          :key="helpBox.key"
          :storage-key="helpBox.key"
          :title="helpBox.title"
          :intro="helpBox.intro"
          :items="helpBox.items"
      />

      <!-- ④ 현재 라운드 -->
      <div class="rounded-xl" style="padding: 20px 24px; background: var(--color-surface); box-shadow: var(--shadow-panel);">
        <SectionLabel title="현재 라운드" />
        <div v-if="data.round" class="flex items-center gap-3 flex-wrap">
          <span class="text-3xl font-bold" style="color: var(--color-ink);">{{ data.round.id }}차 라운드</span>
          <span
            class="text-base font-semibold"
            style="padding: 4px 14px; border-radius: 999px;"
            :style="data.round.status === 'OPEN'
              ? { background: 'var(--color-success-tint)', color: 'var(--color-success-strong)' }
              : { background: 'var(--color-brand-tint)', color: 'var(--color-brand-strong)' }"
          >
            {{ roundStatusLabel(data.round.status) }}
          </span>
          <span class="text-base ml-auto" style="color: var(--color-ink-muted);">개시일 {{ data.round.opened_at.slice(0, 10) }}</span>
        </div>
        <div v-else class="flex items-center justify-between">
          <p class="text-base" style="color: var(--color-ink-muted);">현재 진행 중인 라운드가 없습니다.</p>
        </div>
      </div>

      <!-- ⑤ 학급별 지원자 현황 (라운드 있을 때만) -->
      <template v-if="data.round">
        <div class="rounded-xl overflow-hidden flex flex-col" style="min-height: 200px; background: var(--color-surface); box-shadow: var(--shadow-panel);">
          <div style="padding: 20px 24px 0;">
            <SectionLabel title="이번 라운드 · 학급별 지원자 현황" />
          </div>

          <div v-if="data.classes.length === 0" class="flex-1 flex items-center justify-center text-base" style="color: var(--color-ink-muted);">
            등록된 학급이 없습니다.
          </div>

          <div v-else class="flex flex-col lg:flex-row gap-6" style="padding: 0 24px 20px;">
            <!-- 요약 카드 (lg 미만: 표 위에 가로 배치 / lg 이상: 표 오른쪽에 세로 배치) -->
            <div class="flex flex-col md:flex-row lg:flex-col gap-3 lg:justify-center lg:order-last" style="min-width: 140px;">
              <div class="flex-1 lg:flex-none rounded-xl text-center" style="padding: 16px; background: var(--color-surface-sunken);">
                <p class="text-2xl font-bold" style="color: var(--color-ink);">{{ totalApplicants }}명</p>
                <p class="text-base mt-0.5" style="color: var(--color-ink-muted);">총 지원자</p>
              </div>
              <div class="flex-1 lg:flex-none rounded-xl text-center"
                :style="zeroClassCount > 0
                  ? { padding: '16px', background: 'var(--color-danger-soft)' }
                  : { padding: '16px', background: 'var(--color-success-soft)' }"
              >
                <p class="text-2xl font-bold" :style="zeroClassCount > 0 ? { color: 'var(--color-danger)' } : { color: 'var(--color-success)' }">
                  {{ zeroClassCount }}개
                </p>
                <p class="text-base mt-0.5" :style="zeroClassCount > 0 ? { color: 'var(--color-danger-light)' } : { color: 'var(--color-success-light)' }">
                  미입력 학급
                </p>
              </div>
              <div class="flex-1 lg:flex-none rounded-xl text-center"
                :style="unconfirmedCount > 0
                  ? { padding: '16px', background: 'var(--color-caution-soft)' }
                  : { padding: '16px', background: 'var(--color-success-soft)' }"
              >
                <p class="text-2xl font-bold" :style="unconfirmedCount > 0 ? { color: 'var(--color-caution)' } : { color: 'var(--color-success)' }">
                  {{ unconfirmedCount > 0 ? `${unconfirmedCount}개` : '모두 확정' }}
                </p>
                <p class="text-base mt-0.5" :style="unconfirmedCount > 0 ? { color: 'var(--color-caution)' } : { color: 'var(--color-success-light)' }">
                  미확정 학급
                </p>
              </div>
            </div>

            <!-- 테이블 -->
            <div class="flex-1 rounded-xl overflow-hidden" style="border: 1px solid var(--color-line);">
              <div class="overflow-x-auto">
              <!-- 좁은 폭에서는 줄이지 말고 **가로로 스크롤**한다. min-width 가 없으면 표가
                   칸에 맞춰 찌그러져 "3학 년 1 반" 처럼 글자 단위로 쪼개진다.
                   (src/docs/13_frontend_pitfalls — overflow-x-auto + min-width + 열너비 고정) -->
              <table class="w-full" style="border-collapse: collapse; table-layout: fixed; min-width: 520px;">
                <colgroup>
                  <col style="width: 140px;">   <!-- 학급: "3학년 10반" -->
                  <col style="width: 120px;">   <!-- 담임 -->
                  <col style="width: 130px;">   <!-- 지원자 수: 경고 아이콘 + "0명" -->
                  <col style="width: 130px;">   <!-- 입력 확정: pill 배지 -->
                </colgroup>
                <thead>
                  <tr style="background: var(--color-surface-sunken); border-bottom: 1px solid var(--color-line);">
                    <th class="text-base font-semibold text-left" style="padding: 14px 20px; color: var(--color-ink-soft);">학급</th>
                    <th class="text-base font-semibold text-left" style="padding: 14px 20px; color: var(--color-ink-soft);">담임</th>
                    <th class="text-base font-semibold text-right" style="padding: 14px 20px; color: var(--color-ink-soft);">지원자 수</th>
                    <th class="text-base font-semibold text-center" style="padding: 14px 20px; color: var(--color-ink-soft);">입력 확정</th>
                  </tr>
                </thead>
                <tbody>
                  <tr
                    v-for="c in data.classes"
                    :key="`${c.grade}-${c.class_no}`"
                    style="border-bottom: 1px solid var(--color-line-soft);"
                    :style="{ '--row-bg': c.submitted === 0 ? 'var(--color-danger-tint)' : undefined }"
                    class="cls-row"
                  >
                    <td class="text-base font-semibold" style="padding: 14px 20px; color: var(--color-ink);">
                      {{ c.grade }}학년 {{ c.class_no }}반
                    </td>
                    <td class="text-base" style="padding: 14px 20px; color: var(--color-ink-soft);">
                      {{ c.teacher_name ?? '—' }}
                    </td>
                    <td class="text-base text-right" style="padding: 14px 20px;">
                      <span v-if="c.submitted === 0" class="flex items-center justify-end gap-1 font-bold" style="color: var(--color-danger);">
                        <AlertTriangle :size="16" />
                        0명
                      </span>
                      <span v-else class="font-semibold" style="color: var(--color-ink);">{{ c.submitted }}명</span>
                    </td>
                    <td class="text-base text-center" style="padding: 14px 20px;">
                      <span v-if="c.confirmed"
                        class="font-semibold"
                        style="padding: 3px 10px; border-radius: 999px; background: var(--color-success-soft); color: var(--color-success);">
                        ✓ 확정
                      </span>
                      <span v-else
                        style="padding: 3px 10px; border-radius: 999px; background: var(--color-caution-soft); color: var(--color-caution);">
                        미확정
                      </span>
                    </td>
                  </tr>
                  <!-- 졸업생 행 -->
                  <tr
                    v-if="data.graduated"
                    style="border-bottom: 1px solid var(--color-line-soft);"
                    :style="{ '--row-bg': data.graduated.submitted === 0 ? 'var(--color-danger-tint)' : undefined }"
                    class="cls-row"
                  >
                    <td class="text-base font-semibold" style="padding: 14px 20px; color: var(--color-ink);">졸업생 담당</td>
                    <td class="text-base" style="padding: 14px 20px; color: var(--color-ink-soft);">{{ data.graduated.teacher_name ?? '관리자' }}</td>
                    <td class="text-base text-right" style="padding: 14px 20px;">
                      <span v-if="data.graduated.submitted === 0" class="flex items-center justify-end gap-1 font-bold" style="color: var(--color-danger);">
                        <AlertTriangle :size="16" />
                        0명
                      </span>
                      <span v-else class="font-semibold" style="color: var(--color-ink);">{{ data.graduated.submitted }}명</span>
                    </td>
                    <td class="text-base text-center" style="padding: 14px 20px;">
                      <span v-if="data.graduated.confirmed"
                        class="font-semibold"
                        style="padding: 3px 10px; border-radius: 999px; background: var(--color-success-soft); color: var(--color-success);">
                        ✓ 확정
                      </span>
                      <span v-else
                        style="padding: 3px 10px; border-radius: 999px; background: var(--color-caution-soft); color: var(--color-caution);">
                        미확정
                      </span>
                    </td>
                  </tr>
                </tbody>
              </table>
              </div>
            </div>
          </div>
        </div>

        <!-- ⑥ 모집단위별 지원 현황 -->
        <div class="rounded-xl overflow-hidden flex flex-col" style="min-height: 200px; background: var(--color-surface); box-shadow: var(--shadow-panel);">
          <div style="padding: 20px 24px 0;">
            <SectionLabel title="이번 라운드 · 모집단위별 지원 현황" />
          </div>

          <div v-if="data.universities.length === 0" class="flex-1 flex items-center justify-center text-base" style="color: var(--color-ink-muted);">
            등록된 대학·모집단위가 없습니다.
          </div>

          <div v-else class="rounded-xl overflow-hidden" style="margin: 0 24px 20px; border: 1px solid var(--color-line);">
            <div class="overflow-x-auto">
            <!-- 위 표와 같은 이유로 최소 너비를 준다. 대학 머리글 행이 colspan=4 라
                 열 너비는 colgroup 으로 고정해야 흐트러지지 않는다. -->
            <table class="w-full" style="border-collapse: collapse; table-layout: fixed; min-width: 600px;">
              <colgroup>
                <!-- 88px = 좌우 padding 48px(20+28) + MiniPie 40px.
                     `table-layout: fixed` 에서 col 너비는 **border-box** 라 padding 을
                     빼고 나면 content 폭이 남는다. 48px 로 두면 content 가 0px 이 되어
                     파이가 셀 밖으로 넘쳐 옆 열 글자에 닿는다(감사 M1). -->
                <col style="width: 88px;">    <!-- 정원 파이(MiniPie 40px) -->
                <col>                          <!-- 모집단위명: 남는 폭을 가진다 -->
                <col style="width: 150px;">   <!-- 지원자 / 정원 -->
                <col style="width: 130px;">   <!-- 현황: "105자리 남음" 이 줄바꿈되지 않게 -->
              </colgroup>
              <thead>
                <tr style="background: var(--color-surface-sunken); border-bottom: 1px solid var(--color-line);">
                  <th style="padding: 14px 20px;"></th>
                  <th class="text-base font-semibold text-left" style="padding: 14px 20px; color: var(--color-ink-soft);">모집단위</th>
                  <th class="text-base font-semibold text-left" style="padding: 14px 20px; color: var(--color-ink-soft);">지원자 / 정원</th>
                  <th class="text-base font-semibold text-right" style="padding: 14px 20px; color: var(--color-ink-soft);">현황</th>
                </tr>
              </thead>
              <tbody>
                <template v-for="univ in data.universities" :key="univ.univ_id">
                  <!-- 대학 헤더 행 -->
                  <tr style="background: var(--color-surface-sunken); border-bottom: 1px solid var(--color-line);">
                    <td colspan="4" style="padding: 12px 20px;">
                      <span class="text-base font-bold" style="color: var(--color-ink);">{{ univ.univ_name }}</span>
                      <span v-if="univ.total_quota !== null" class="text-base ml-3" style="color: var(--color-ink-faint);">
                        총 정원 {{ univ.total_quota }}명
                      </span>
                      <span v-if="univ.tracks.length === 0" class="text-base ml-3" style="color: var(--color-ink-muted);">
                        (모집단위 없음)
                      </span>
                    </td>
                  </tr>
                  <!-- 모집단위 행 -->
                  <tr
                    v-for="track in univ.tracks"
                    :key="track.track_id"
                    class="hover:bg-slate-50"
                    style="border-bottom: 1px solid var(--color-line-soft); transition: background 0.1s;"
                  >
                    <!-- 파이 차트 or 무제한 표시 -->
                    <td style="padding: 14px 20px 14px 28px;">
                      <MiniPie
                        v-if="track.unit_quota !== null"
                        :filled="track.applicants"
                        :total="track.unit_quota"
                        :size="40"
                      />
                      <span v-else class="text-base font-semibold" style="color: var(--color-ink-muted);">∞</span>
                    </td>
                    <!-- 모집단위명 -->
                    <td class="text-base" style="padding: 14px 20px; color: var(--color-ink);">{{ track.track_name }}</td>
                    <!-- 지원자/정원 -->
                    <td class="text-base tabular-nums" style="padding: 14px 20px;">
                      <span v-if="track.unit_quota !== null">
                        <span class="font-semibold"
                          :style="track.applicants >= track.unit_quota ? { color: 'var(--color-danger)' } : { color: 'var(--color-ink)' }">
                          {{ track.applicants }}
                        </span>
                        <span style="color: var(--color-ink-ghost);"> / </span>
                        <span style="color: var(--color-ink-soft);">{{ track.unit_quota }}명</span>
                      </span>
                      <span v-else class="font-semibold" style="color: var(--color-ink);">{{ track.applicants }}명</span>
                    </td>
                    <!-- 현황 배지 -->
                    <td class="text-right" style="padding: 14px 20px;">
                      <template v-if="track.unit_quota !== null">
                        <span v-if="track.applicants >= track.unit_quota"
                          class="text-base font-semibold"
                          style="padding: 3px 12px; border-radius: 999px; background: var(--color-danger-soft); color: var(--color-danger);">
                          마감
                        </span>
                        <span v-else-if="track.applicants === 0"
                          class="text-base font-semibold"
                          style="padding: 3px 12px; border-radius: 999px; background: var(--color-surface-muted); color: var(--color-ink-faint);">
                          미지원
                        </span>
                        <span v-else class="text-base" style="color: var(--color-ink-faint);">
                          {{ track.unit_quota - track.applicants }}자리 남음
                        </span>
                      </template>
                      <span v-else
                        class="text-base font-semibold"
                        style="padding: 3px 12px; border-radius: 999px; background: var(--color-surface-muted); color: var(--color-ink-faint);">
                        무제한
                      </span>
                    </td>
                  </tr>
                </template>
              </tbody>
            </table>
            </div>
          </div>
        </div>
      </template>

      <!-- ⑦ 전체 누적 통계 (항상 표시) -->
      <div class="rounded-xl" style="padding: 20px 24px; background: var(--color-surface); box-shadow: var(--shadow-panel);">
        <SectionLabel title="전체 누적 통계" />
        <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-3">
          <div v-for="stat in allTimeStats" :key="stat.label"
            class="rounded-xl text-center"
            style="padding: 18px 12px; background: var(--color-surface-sunken);">
            <p class="text-2xl font-bold" style="color: var(--color-ink);">{{ stat.value }}</p>
            <p class="text-base mt-0.5" style="color: var(--color-ink-muted);">{{ stat.label }}</p>
          </div>
        </div>
      </div>

    </div>
  </div>
</template>

<script setup>
import { ref, computed, onMounted, inject, h } from 'vue'
import { Copy, Check, AlertTriangle, CheckCircle2, XCircle, ArrowRight } from 'lucide-vue-next'
import { getOverview, getClasses, getStudents, getAreas, getUniversities } from '../../api/admin.js'
import { roundStatusLabel } from '../../data/roundStatus.js'

import MiniPie from './MiniPie.vue'
import HelpBox from '../common/HelpBox.vue'
import ProductInfoCard from '../common/ProductInfoCard.vue'
import { useAppInfoStore } from '../../stores/appInfo.js'


// ── 섹션 레이블 헬퍼 컴포넌트 (인라인) ─────────────────────────
const SectionLabel = {
  props: ['title'],
  setup(props) {
    return () => h('div', { class: 'flex items-center gap-3 mb-4' }, [
      h('span', { class: 'text-base font-semibold', style: 'color: var(--color-ink-muted); text-transform: uppercase; letter-spacing: 0.07em;' }, props.title),
      h('div', { class: 'flex-1', style: 'height: 1px; background: var(--color-line-soft);' }),
    ])
  },
}

const appInfo = useAppInfoStore()
const setActiveTab = inject('setActiveTab', () => {})

// ── 상태 ──────────────────────────────────────────────────────
const data    = ref(null)
const loading = ref(true)
const error   = ref('')
const copied  = ref(false)

// null = 아직 로드 전 또는 로드 실패(카드 숨김)
const readiness = ref(null)

async function loadReadiness() {
  try {
    const [classes, studentPage, areas, univs] = await Promise.all([
      getClasses(),
      getStudents({ page: 1, per_page: 1 }),
      getAreas(),
      getUniversities(),
    ])
    readiness.value = {
      classes:  classes.filter(c => !(c.grade === 0 && c.class_no === 0)).length,
      students: studentPage.total,
      areas:    areas.length,
      univs:    univs.length,
    }
  } catch {
    readiness.value = null
  }
}

// ── 체크리스트 ────────────────────────────────────────────────
const checklist = computed(() => {
  if (!readiness.value) return null
  const r = readiness.value
  return [
    { key: 'classes',  label: '학급 등록',     desc: '담임교사 계정을 생성합니다',            count: r.classes,  unit: '개 학급', tab: 'classes' },
    { key: 'students', label: '학생 명단 등록', desc: '추천 대상 재학생·졸업생 명단을 입력합니다',      count: r.students, unit: '명',     tab: 'students' },
    { key: 'areas',    label: '전형요소 설정',  desc: '학교장추천 선발을 위한 영역과 배점을 정합니다',             count: r.areas,    unit: '개 항목', tab: 'areas' },
    { key: 'univs',    label: '대학 설정',      desc: '지원할 대학·모집단위와 정원을 정합니다',  count: r.univs,    unit: '개 대학', tab: 'univs' },
  ]
})

const allReady = computed(() => checklist.value?.every(item => item.count > 0) ?? false)

// ── 파생값 ────────────────────────────────────────────────────
const totalApplicants = computed(() => {
  const classSum = data.value?.classes.reduce((s, c) => s + c.submitted, 0) ?? 0
  const gradSum  = data.value?.graduated?.submitted ?? 0
  return classSum + gradSum
})
const zeroClassCount = computed(() => {
  let count = data.value?.classes.filter(c => c.submitted === 0).length ?? 0
  if (data.value?.graduated && data.value.graduated.submitted === 0) count++
  return count
})
const unconfirmedCount = computed(() => {
  let count = data.value?.classes.filter(c => !c.confirmed).length ?? 0
  if (data.value?.graduated && !data.value.graduated.confirmed) count++
  return count
})
const helpBox = computed(() => {
  if (!data.value) return null
  const round = data.value.round
  if (!round) {
    if (data.value.all_time.total_rounds === 0) {
      return {
        key: 'overview-first',
        title: '도움말 — 처음 시작하기',
        intro: '이 화면은 시스템의 전체 현황을 한눈에 보여줍니다. 아직 진행 중인 라운드가 없습니다.',
        items: [
          '처음 사용하신다면 왼쪽 메뉴에서 [학급 관리] → [학생 관리] → [전형요소 설정] → [대학 설정] 순서로 기초 정보를 먼저 입력하세요.',
          '준비가 끝나면 [라운드 관리]에서 "+ 라운드 열기"를 눌러 담임교사의 입력을 시작할 수 있습니다.',
          '자세한 사용 방법은 왼쪽 아래 [매뉴얼] 메뉴에서 볼 수 있습니다.',
        ],
      }
    }
    return {
      key: 'overview-idle',
      title: '도움말 — 진행 중인 라운드 없음',
      intro: '이전 라운드는 모두 마감되었고, 지금은 진행 중인 라운드가 없습니다.',
      items: [
        '추가 추천이 필요하면 [라운드 관리]에서 "+ 라운드 열기"로 다음 차수를 시작하세요.',
        '이전 라운드의 결과는 [라운드 관리]에서 해당 라운드를 선택해 다시 확인하거나 내려받을 수 있습니다.',
      ],
    }
  }
  if (round.status === 'OPEN') {
    return {
      key: 'overview-open',
      title: '도움말 — 라운드 진행 중',
      intro: '지금은 담임교사들이 지원자를 등록하는 기간입니다.',
      items: [
        '아래 "학급별 지원자 현황"에서 학급별 입력 상황을 확인하세요. 빨간색으로 표시된 학급은 아직 지원자를 한 명도 등록하지 않은 학급입니다.',
        '위의 "서버 접속 정보" 주소를 담임교사들에게 알려주세요. 담임교사는 이 주소로 접속해 로그인합니다.',
        '모든 담임교사의 입력이 끝나면 [라운드 관리]에서 "종료하기"를 눌러 입력을 마감하세요.',
      ],
    }
  }
  return {
    key: 'overview-closed',
    title: '도움말 — 입력 종료, 추천 확정 단계',
    intro: '담임교사 입력이 종료되었습니다. 이제 관리자가 추천자를 확정할 차례입니다.',
    items: [
      '[라운드 관리]에서 이 라운드를 선택한 뒤 [결과] 탭에서 "자동 추천 확정"을 누르거나 학생별로 "추천 확정"을 누르세요.',
      '추천 확정이 모두 끝나면 "마감하기"를 눌러 결과를 담임교사에게 공개하세요.',
      '입력을 다시 받아야 하면 "다시 열기"를 누르면 됩니다.',
    ],
  }
})

const allTimeStats = computed(() => {
  if (!data.value) return []
  const t = data.value.all_time
  return [
    { label: '진행된 라운드 차수',  value: `${t.total_rounds}차` },
    { label: '누적 지원자',  value: `${t.total_applicants}명` },
    { label: '확정 추천자',  value: `${t.confirmed}명` },
    { label: '포기자',       value: `${t.abandoned}명` },
  ]
})

// ── 데이터 로드 ───────────────────────────────────────────────
onMounted(async () => {
  loadReadiness() // 개요 로드와 병렬 실행 — 실패해도 체크리스트 카드만 숨겨진다
  try {
    data.value = await getOverview()
  } catch (e) {
    error.value = e.response?.data ?? e.message ?? '데이터를 불러오지 못했습니다.'
  } finally {
    loading.value = false
  }
})

// ── 클립보드 복사 ─────────────────────────────────────────────
function handleCopy() {
  const url = `http://${data.value.server_addr}`
  const markCopied = () => {
    copied.value = true
    setTimeout(() => { copied.value = false }, 2000)
  }
  if (navigator.clipboard) {
    navigator.clipboard.writeText(url).then(markCopied)
  } else {
    const el = document.createElement('textarea')
    el.value = url
    el.style.cssText = 'position:fixed;opacity:0'
    document.body.appendChild(el)
    el.select()
    document.execCommand('copy')
    document.body.removeChild(el)
    markCopied()
  }
}
</script>

<style scoped>
/* 인라인 background 와 hover:bg-* 를 한 tr 에 같이 쓰면 인라인이 이겨서
   색이 있는 행(미제출)만 호버가 먹지 않는다 — 행마다 동작이 달라진다.
   배경을 td 로 내리고 호버는 위에 겹친다. src/docs/13_frontend_pitfalls.md §2 */
.cls-row td {
  background-color: var(--row-bg, transparent);
  transition: box-shadow 0.12s ease, background-color 0.12s ease;
}
.cls-row:hover td {
  box-shadow: inset 0 0 0 999px var(--color-row-hover);
}
</style>
