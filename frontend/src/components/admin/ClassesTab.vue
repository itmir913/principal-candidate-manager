<template>
  <div class="py-8 px-4 sm:px-10">

    <!-- 페이지 헤더 -->
    <div class="flex items-end justify-between flex-wrap gap-3 mb-5">
      <div>
        <p class="text-base mb-1" style="color: var(--color-ink-muted);">관리자</p>
        <h1 class="text-2xl font-semibold" style="color: var(--color-ink); margin: 0;">학급 관리</h1>
      </div>
      <div class="flex flex-wrap items-center gap-2">
        <button
            class="flex items-center gap-1.5 text-base font-medium rounded-lg disabled:opacity-40"
            style="padding: 9px 16px; border: 1px solid var(--color-line); background: var(--color-surface); color: var(--color-ink-soft); cursor: pointer;"
            :disabled="uploading || downloading"
            @click="dlTemplate"
        >양식 다운로드</button>
        <label
            class="flex items-center gap-1.5 text-base font-medium rounded-lg cursor-pointer"
            :class="uploading ? 'opacity-60' : ''"
            style="padding: 9px 16px; background: var(--color-brand); color: var(--color-ink-invert);"
        >
          {{ uploading ? '가져오는 중…' : '가져오기' }}
          <input type="file" accept=".xlsx,.csv" class="hidden" :disabled="uploading" @change="onFileChange" />
        </label>
        <span style="color: var(--color-ink-ghost); user-select: none;">|</span>
        <button
            class="flex items-center gap-1.5 text-base font-medium rounded-lg disabled:opacity-40"
            style="padding: 9px 16px; border: none; background: var(--color-success); color: var(--color-ink-invert); cursor: pointer;"
            :disabled="showAddForm"
            @click="showAddForm = true"
        >+ 추가</button>
        <span style="color: var(--color-ink-ghost); user-select: none;">|</span>
        <button
          class="flex items-center gap-1.5 text-base font-medium rounded-lg disabled:opacity-40"
          style="padding: 9px 16px; border: 1px solid var(--color-line); background: var(--color-surface); color: var(--color-ink-soft); cursor: pointer;"
          :disabled="uploading || downloading"
          @click="dlExport"
        >전체 목록 다운로드</button>
      </div>
    </div>

    <HelpBox class="mb-5" storage-key="classes" :title="HELP.title" :intro="HELP.intro" :items="HELP.items" />

    <!-- 업로드 결과 -->
    <div v-if="importResult" class="mb-5 rounded-xl text-base"
      :style="{
        padding: '14px 18px',
        border: importResult.errors.length ? '1px solid var(--color-danger-line-strong)' : '1px solid var(--color-success-line-strong)',
        background: importResult.errors.length ? 'var(--color-danger-soft)' : 'var(--color-success-soft)',
        color: importResult.errors.length ? 'var(--color-danger-ink)' : 'var(--color-success-strong)',
      }">
      <p class="font-semibold mb-1">
        {{ importResult.errors.length
          ? '오류 발생 — 가져오기 실패'
          : `완료 — 신규 ${importResult.inserted}건, 수정 ${importResult.updated}건` }}
      </p>
      <ul v-if="importResult.errors.length" class="list-disc list-inside space-y-0.5">
        <li v-for="(e, i) in importResult.errors" :key="i">{{ e }}</li>
      </ul>
    </div>

    <!-- 학급 추가 폼 -->
    <div v-if="showAddForm" class="mb-5 rounded-xl"
      style="padding: 20px 22px; background: var(--color-surface); box-shadow: var(--shadow-panel);">
      <h3 class="text-lg font-semibold mb-4" style="color: var(--color-ink);">새 학급 추가</h3>
      <div class="flex gap-4 items-end flex-wrap">
        <div>
          <label class="block text-base font-medium mb-1.5" style="color: var(--color-ink-faint);">학년</label>
          <input v-model.number="newGrade" type="number" min="1" max="3"
            class="text-base focus:outline-none focus:ring-2 focus:ring-blue-400"
            style="width: 72px; border: 1px solid var(--color-line); border-radius: 8px; padding: 9px 12px;"
            placeholder="3" />
        </div>
        <div>
          <label class="block text-base font-medium mb-1.5" style="color: var(--color-ink-faint);">반</label>
          <input v-model.number="newClassNo" type="number" min="1"
            class="text-base focus:outline-none focus:ring-2 focus:ring-blue-400"
            style="width: 72px; border: 1px solid var(--color-line); border-radius: 8px; padding: 9px 12px;"
            placeholder="1" />
        </div>
        <div>
          <label class="block text-base font-medium mb-1.5" style="color: var(--color-ink-faint);">담임명</label>
          <input v-model="newTeacherName" type="text"
            class="text-base focus:outline-none focus:ring-2 focus:ring-blue-400"
            style="width: 140px; border: 1px solid var(--color-line); border-radius: 8px; padding: 9px 12px;"
            placeholder="홍길동" />
        </div>
        <div>
          <label class="block text-base font-medium mb-1.5" style="color: var(--color-ink-faint);">
            비밀번호 <span style="color: var(--color-ink-muted);">(4글자 이상)</span>
          </label>
          <input v-model="newPassword" type="password"
            class="text-base focus:outline-none focus:ring-2 focus:ring-blue-400"
            :style="{
              width: '170px', border: '1px solid', borderRadius: '8px', padding: '9px 12px',
              borderColor: newPassword && newPassword.length < 4 ? 'var(--color-danger-light)' : 'var(--color-line)',
            }" />
        </div>
        <div class="flex gap-2 items-center">
          <button
            class="text-base font-semibold rounded-lg disabled:opacity-40"
            style="padding: 9px 20px; border: none; background: var(--color-brand); color: var(--color-ink-invert); cursor: pointer;"
            :disabled="saving"
            @click="addRow"
          >{{ saving ? '저장 중…' : '저장' }}</button>
          <button
            class="text-base rounded-lg"
            style="padding: 9px 20px; border: 1px solid var(--color-line); background: var(--color-surface); color: var(--color-ink-faint); cursor: pointer;"
            @click="cancelAdd"
          >취소</button>
          <span v-if="newPassword && newPassword.length < 4" class="text-base" style="color: var(--color-danger);">
            비밀번호를 4글자 이상 입력하세요
          </span>
        </div>
      </div>
    </div>

    <p v-if="error" class="text-base mb-3" style="color: var(--color-danger);">{{ error }}</p>

    <!-- 학급 테이블 -->
    <div class="rounded-xl overflow-hidden"
      style="background: var(--color-surface); box-shadow: var(--shadow-panel);">
      <div class="overflow-x-auto">
        <table style="border-collapse: collapse; table-layout: fixed; width: 100%; min-width: 660px;">
          <colgroup>
            <col style="width: 80px;">
            <col style="width: 70px;">
            <col style="width: 160px;">
            <col>
          </colgroup>
          <thead>
            <tr style="background: var(--color-surface-sunken); border-bottom: 1px solid var(--color-line);">
              <th class="text-base font-semibold text-left" style="padding: 14px 20px; color: var(--color-ink-soft);">학년</th>
              <th class="text-base font-semibold text-left" style="padding: 14px 20px; color: var(--color-ink-soft);">반</th>
              <th class="text-base font-semibold text-left" style="padding: 14px 20px; color: var(--color-ink-soft);">담임명</th>
              <th class="text-base font-semibold text-left" style="padding: 14px 20px; color: var(--color-ink-soft);">편집</th>
            </tr>
          </thead>
          <tbody>
            <template v-for="row in classes" :key="`${row.grade}-${row.class_no}`">
              <!-- 일반 행 -->
              <tr v-if="editing?.grade !== row.grade || editing?.class_no !== row.class_no"
                style="border-bottom: 1px solid var(--color-line-soft); transition: background 0.1s;"
                class="hover:bg-slate-50">
                <td class="text-base" style="padding: 14px 20px; color: var(--color-ink);">{{ row.grade }}</td>
                <td class="text-base" style="padding: 14px 20px; color: var(--color-ink);">{{ row.class_no }}</td>
                <td class="text-base" style="padding: 14px 20px; color: var(--color-ink);">{{ row.teacher_name ?? '-' }}</td>
                <td style="padding: 14px 20px;">
                  <div class="flex gap-3">
                    <button class="text-base font-medium disabled:opacity-40"
                      style="color: var(--color-brand); background: none; border: none; cursor: pointer; padding: 0;"
                      :disabled="saving" @click="startEdit(row)">편집</button>
                    <button class="text-base font-medium disabled:opacity-40"
                      style="color: var(--color-danger); background: none; border: none; cursor: pointer; padding: 0;"
                      :disabled="saving" @click="remove(row)">삭제</button>
                  </div>
                </td>
              </tr>
              <!-- 편집 행 -->
              <tr v-else style="background: var(--color-brand-soft); border-bottom: 1px solid var(--color-brand-line);">
                <td class="text-base" style="padding: 14px 20px; color: var(--color-ink);">{{ row.grade }}</td>
                <td class="text-base" style="padding: 14px 20px; color: var(--color-ink);">{{ row.class_no }}</td>
                <td style="padding: 10px 20px;">
                  <input v-model="editTeacherName" type="text"
                    class="text-base focus:outline-none focus:ring-2 focus:ring-blue-400"
                    style="width: 120px; border: 1px solid var(--color-brand-line-strong); border-radius: 6px; padding: 7px 10px;" />
                </td>
                <td style="padding: 10px 20px;">
                  <div class="flex gap-2 items-center flex-wrap">
                    <input v-model="editPassword" type="password" placeholder="새 비밀번호"
                      class="text-base focus:outline-none focus:ring-2 focus:ring-blue-400"
                      style="width: 140px; border: 1px solid var(--color-brand-line-strong); border-radius: 6px; padding: 7px 10px;" />
                    <button
                      class="text-base font-semibold rounded-lg disabled:opacity-40"
                      style="padding: 7px 16px; border: none; background: var(--color-brand); color: var(--color-ink-invert); cursor: pointer;"
                      :disabled="saving"
                      @click="saveEdit(row)"
                    >{{ saving ? '저장 중…' : '저장' }}</button>
                    <button
                      class="text-base rounded-lg"
                      style="padding: 7px 16px; border: 1px solid var(--color-line); background: var(--color-surface); color: var(--color-ink-faint); cursor: pointer;"
                      :disabled="saving" @click="editing = null"
                    >취소</button>
                  </div>
                </td>
              </tr>
            </template>
            <tr v-if="classes.length === 0">
              <td colspan="4" class="text-base text-center" style="padding: 48px 20px; color: var(--color-ink-muted);">
                등록된 학급이 없습니다. 양식을 다운로드하여 업로드하세요.
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, onMounted } from 'vue'
import { getClasses, upsertClass, deleteClass, downloadClassTemplate, exportClasses, importClasses, blobErrMsg } from '../../api/admin.js'
import HelpBox from '../common/HelpBox.vue'
import { dialog } from '../common/dialog.js'

const HELP = {
  title: '도움말 — 학급 관리',
  intro: '담임교사 계정을 만드는 곳입니다. 학급을 등록하면 그 학급의 담임교사가 로그인할 수 있는 계정이 자동으로 만들어집니다.',
  items: [
    '"양식 다운로드"로 엑셀 양식을 받아 학년·반·담임명·비밀번호를 채운 뒤 "가져오기"로 업로드하세요.',
    '학급이 몇 개 없다면 "+ 추가" 버튼으로 하나씩 직접 입력해도 됩니다.',
    '담임교사는 로그인 화면에서 자기 학급을 선택하고 여기서 정한 비밀번호를 입력해 접속합니다.',
    { text: '가져오기는 같은 학년·반이 이미 있으면 정보를 덮어씁니다. 비밀번호를 바꿨다면 담임교사에게 새 비밀번호를 알려주세요.', warn: true },
  ],
}

const classes = ref([])
const error = ref('')
const editing = ref(null)
const editTeacherName = ref('')
const editPassword = ref('')
const saving = ref(false)
const uploading = ref(false)
const downloading = ref(false)
const importResult = ref(null)

const showAddForm = ref(false)
const newGrade = ref(3)
const newClassNo = ref(1)
const newTeacherName = ref('')
const newPassword = ref('')

async function load() {
  try {
    classes.value = (await getClasses()).filter(r => !(r.grade === 0 && r.class_no === 0))
  } catch (e) {
    error.value = e.response?.data ?? e.message
  }
}

function startEdit(row) {
  editing.value = { grade: row.grade, class_no: row.class_no }
  editTeacherName.value = row.teacher_name ?? ''
  editPassword.value = ''
}

async function saveEdit(row) {
  const body = {}
  if (editTeacherName.value !== (row.teacher_name ?? '')) body.teacher_name = editTeacherName.value
  if (editPassword.value) body.password = editPassword.value
  saving.value = true
  error.value = ''
  try {
    await upsertClass(row.grade, row.class_no, body)
    editing.value = null
    await load()
  } catch (e) {
    error.value = e.response?.data ?? e.message
  } finally {
    saving.value = false
  }
}

async function addRow() {
  if (!newGrade.value || !newClassNo.value) { error.value = '학년과 반을 입력하세요.'; return }
  if (!newPassword.value) { error.value = '비밀번호를 설정해야 합니다.'; return }
  const body = {}
  if (newTeacherName.value) body.teacher_name = newTeacherName.value
  body.password = newPassword.value
  saving.value = true
  error.value = ''
  try {
    await upsertClass(newGrade.value, newClassNo.value, body)
    cancelAdd()
    await load()
  } catch (e) {
    error.value = e.response?.data ?? e.message
  } finally {
    saving.value = false
  }
}

async function remove(row) {
  if (!(await dialog.confirm({
    title: '학급 삭제',
    message: `${row.grade}학년 ${row.class_no}반을 삭제하시겠습니까?\n해당 학급의 담임교사 로그인 계정도 함께 삭제됩니다.`,
    confirmText: '삭제',
    level: 'danger',
    dangerNotice: '삭제된 학급과 계정 정보는 복구할 수 없습니다.',
    finalConfirmText: '영구 삭제',
  }))) return
  saving.value = true
  error.value = ''
  try {
    await deleteClass(row.grade, row.class_no)
    await load()
  } catch (e) {
    error.value = e.response?.data ?? e.message
  } finally {
    saving.value = false
  }
}

function cancelAdd() {
  showAddForm.value = false
  newGrade.value = 1
  newClassNo.value = 1
  newTeacherName.value = ''
  newPassword.value = ''
  error.value = ''
}

function saveBlob(response, filename) {
  const url = URL.createObjectURL(new Blob([response.data]))
  const a = document.createElement('a')
  a.href = url
  a.download = filename
  a.click()
  URL.revokeObjectURL(url)
}

async function dlTemplate() {
  downloading.value = true
  try {
    const res = await downloadClassTemplate()
    saveBlob(res, 'classes_template.xlsx')
  } catch (e) {
    error.value = await blobErrMsg(e)
  } finally {
    downloading.value = false
  }
}

async function dlExport() {
  downloading.value = true
  try {
    const res = await exportClasses()
    saveBlob(res, 'classes.xlsx')
  } catch (e) {
    error.value = await blobErrMsg(e)
  } finally {
    downloading.value = false
  }
}

async function onFileChange(evt) {
  const file = evt.target.files?.[0]
  if (!file) return
  error.value = ''
  importResult.value = null
  uploading.value = true
  try {
    importResult.value = await importClasses(file)
    await load()
  } catch (e) {
    const d = e.response?.data
    if (d != null && typeof d === 'object' && Array.isArray(d.errors)) {
      importResult.value = d
    } else {
      error.value = typeof d === 'string' ? d : (e.message ?? '오류가 발생했습니다')
    }
  } finally {
    uploading.value = false
    evt.target.value = ''
  }
}

onMounted(load)
</script>
