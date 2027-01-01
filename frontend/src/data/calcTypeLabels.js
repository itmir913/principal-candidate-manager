/** 전형요소 계산 유형(`calc_type`)의 화면 표시 이름. 모르는 값은 그대로 보인다. */
const CALC_TYPE_LABELS = { NUMERIC: '수치형 입력', CATEGORY: '선택형 입력', MANUAL: '점수 직접 입력' }

export function calcTypeLabel(v) { return CALC_TYPE_LABELS[v] ?? v }
