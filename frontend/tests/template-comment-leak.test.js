import { describe, it, expect } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'
import { parse } from '@vue/compiler-sfc'

// HTML 주석 본문에 닫는 표시를 적으면 주석이 거기서 끝나고, 뒤의 글이 화면에 나온다.
// 새어 나온 글에는 원래의 닫는 표시가 일반 텍스트로 남으므로 그것을 찾는다.
// 남지 않는 형태의 누출은 이 검사로 잡히지 않는다.
const SRC = path.resolve(__dirname, '../src')
const vueFiles = fs.readdirSync(SRC, { recursive: true }).filter(f => f.endsWith('.vue'))

function leaked(node, out = []) {
  if (node.type === 2 && node.content.includes('-->')) out.push(node.content.trim().slice(0, 60))
  for (const child of node.children ?? []) leaked(child, out)
  return out
}

describe('템플릿 주석이 화면에 새지 않는다', () => {
  it.each(vueFiles)('%s', file => {
    const { descriptor } = parse(fs.readFileSync(path.join(SRC, file), 'utf8'))
    expect(descriptor.template ? leaked(descriptor.template.ast) : []).toEqual([])
  })
})
