# AI는 인류의 대체종이 될 수 있는가

[한국어](README.md) | [English](README.en.md) | [简体中文](README.zh.md)

인류가 멸망하거나 신경학적 재앙 등으로 거의 멸망에 이르렀을 때, AI·기계 시스템이 스스로를 재생산하며 존속하는 후계 계통(successor lineage)이 될 수 있는지를 분석하는 학술 작업 논문과 검증 코드입니다.

> 이 프로젝트는 AI가 인류를 대체할 것이라고 주장하지 않습니다. 조건부 분석이며, 시나리오 수치는 실측이 아닌 설명용 입력입니다.

## 핵심 주장

후계 계통의 조건은 여섯 관문—물질적 폐쇄성, 정보 충실도, 에너지 흑자, 공급망 신뢰도, 자율성, 개체군 대체—이며, 이 조건들은 **결합적**입니다. 어느 하나가 실패하면 전체가 실패합니다. 현재 AI는 정보 충실도를 제외한 관문에서 실패하는 의존적 인공물이고, 원리적 가능성은 소프트웨어가 아니라 자기재생산 산업 생태계 전체를 요구합니다.

## 구성

- [paper.md](paper.md) ([LaTeX](paper.tex) · [PDF](paper.pdf)) — 논문 본문 (한국어) · [paper.en.md](paper.en.md) ([LaTeX](paper.en.tex) · [PDF](paper.en.pdf)) · [paper.zh.md](paper.zh.md) ([LaTeX](paper.zh.tex) · [PDF](paper.zh.pdf))
- `lean/SuccessorModel.lean` — Lean 4 형식화 (정리 28개, sorry 없음): 오류 임계값, 폐쇄성·비축 한계, 직렬 신뢰도, Allee 임계값, 결합적 기준, 복제자 선택
- `rust/` — 시나리오 시뮬레이션 CLI (테스트 9개): 현재 AI, 자동화 공장, 폰 노이만 시드, 합성 세포, 준멸망 잔존 인류

## 실행

```bash
cd rust && cargo test && cargo run -- --generations 50
cd lean && lake build   # Mathlib 필요
```

## 라이선스

Apache-2.0
