import { describe, it, expect } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'

// glass.css 가 겨냥하는 클래스·속성을 어느 화면도 달지 않으면 규칙이 조용히 죽는다.
// 이름이 소스에 있는지만 본다 — 올바른 요소에 달렸는지는 이 검사가 알 수 없다.
const SRC = path.resolve(__dirname, '../src')
const css = fs.readFileSync(path.join(SRC, 'styles/glass.css'), 'utf8').replace(/\/\*[\s\S]*?\*\//g, '')
const vue = fs.readdirSync(SRC, { recursive: true }).filter(f => f.endsWith('.vue'))
  .map(f => fs.readFileSync(path.join(SRC, f), 'utf8')).join('\n')

// Tailwind 유틸리티 등 화면이 아닌 곳에서도 오는 이름은 따로 보지 않는다
const selectors = css.replace(/\{[^{}]*\}/g, '{}')
const classes = [...new Set([...selectors.matchAll(/\.([a-zA-Z][\w-]*)/g)].map(m => m[1]))]
const attrs = [...new Set([...selectors.matchAll(/\[(data-[\w-]+)/g)].map(m => m[1]))]

describe('glass.css 의 선택자가 화면에 연결돼 있다', () => {
  it.each(classes)('.%s', name => {
    expect(vue).toMatch(new RegExp(`(?<![\\w-])${name}(?![\\w-])`))
  })
  it.each(attrs)('[%s]', name => {
    expect(vue).toContain(name)
  })
  // 테두리 선언이 var(--rim) 을 쓰므로, 역할마다 정의가 없으면 선이 통째로 사라진다
  it.each(['primary', 'confirm', 'danger', 'caution', 'secondary'])('%s 역할은 --rim 을 정의한다', role => {
    expect(css).toMatch(new RegExp(`\\[data-role="${role}"\\]\\s*\\{[^}]*--rim:`))
  })
})
