/**
 * 단추 글자는 두 줄로 쪼개지지 않는다("취/소").
 *
 * 판별력의 소재: 소스 글자를 읽는 검사다 — jsdom 은 Tailwind CSS 를 만들지 않아 실제 줄바꿈은
 * 볼 수 없다. 잡는 것은 ① style.css 의 기본 규칙이 지워지는 것 ② 허용 목록에 없는 단추가
 * 줄바꿈을 되살리는 것 ③ 다른 CSS 가 단추에 white-space 를 거는 것이다.
 * 잡지 못하는 것: 좁은 칸에서 nowrap 때문에 넘치는 것, script 의 값으로 주는 class·style,
 * 선택자에 button·data-role·.btn 이 없는 CSS 가 단추에 닿는 것, @apply.
 */
import { describe, it, expect } from 'vitest'
import { readFileSync, readdirSync } from 'node:fs'
import { join, relative } from 'node:path'
import { fileURLToPath } from 'node:url'

const SRC = fileURLToPath(new URL('../src', import.meta.url))
const files = (ext) => readdirSync(SRC, { recursive: true })
  .filter((f) => f.endsWith(ext))
  .map((f) => join(SRC, f))
const read = (p) => readFileSync(p, 'utf8')
// CI 는 Windows 다 — 경로 구분자를 맞춰야 허용 목록의 키와 비교된다
const rel = (p) => relative(SRC, p).replaceAll('\\', '/')
const stripComments = (s) => s.replace(/\/\*[\s\S]*?\*\//g, '').replace(/<!--[\s\S]*?-->/g, '')

// 긴 글을 담아 줄바꿈해야 하는 단추. 값은 그 단추 안에 있는 글자다.
const MAY_WRAP = {
  'components/admin/RoundsTab.vue': ['app.department_name ||', 'r.department_name ||'],
  'components/teacher/ResultsTab.vue': ['r.department_name ||'],
  'components/common/HelpBox.vue': ['{{ title }}'],
}

const BUTTON = /<(button|label|a)\b((?:[^>"']|"[^"]*"|'[^']*')*)>([\s\S]*?)<\/\1>/g
const WRAPS = /whitespace-(?!nowrap)[a-z-]+|white-space\s*:(?!\s*nowrap)|whiteSpace|text-wrap|(?<![\w-])break-(all|words)/

describe('단추 줄바꿈', () => {
  it('style.css 의 base 층이 단추를 nowrap 으로 둔다', () => {
    const css = stripComments(read(join(SRC, 'style.css')))
    expect(css).toMatch(/@layer base\s*\{\s*button,\s*label\[data-role\],\s*a\[data-role\]\s*\{\s*white-space:\s*nowrap;\s*\}/)
  })

  it('허용 목록 밖의 단추는 줄바꿈을 되살리지 않는다', () => {
    const found = {}
    for (const file of files('.vue')) {
      const name = rel(file)
      for (const [, tag, attrs, body] of stripComments(read(file)).matchAll(BUTTON)) {
        if (tag !== 'button' && !attrs.includes('data-role')) continue
        if (!WRAPS.test(attrs + body)) continue
        const key = (MAY_WRAP[name] ?? []).find((k) => body.includes(k))
        ;(found[name] ??= []).push(key ?? `허용 목록에 없음: ${body.trim().slice(0, 40)}`)
      }
    }
    expect(found).toEqual(MAY_WRAP)
  })

  it('다른 CSS 규칙이 단추의 줄바꿈을 바꾸지 않는다', () => {
    const offenders = []
    for (const file of [...files('.css'), ...files('.vue')]) {
      let css = stripComments(read(file))
      if (file.endsWith('.vue')) css = [...css.matchAll(/<style[^>]*>([\s\S]*?)<\/style>/g)].map((m) => m[1]).join('\n')
      for (const [, selector, body] of css.matchAll(/([^{}]+)\{([^{}]*)\}/g)) {
        if (!/(white-space|text-wrap)\s*:(?!\s*nowrap)/.test(body)) continue
        if (/button|data-role|\.btn/.test(selector)) offenders.push(`${rel(file)}: ${selector.trim()}`)
      }
    }
    expect(offenders).toEqual([])
  })
})
