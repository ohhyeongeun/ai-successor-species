# AI 能成为人类的替代物种吗

[한국어](README.md) | [English](README.en.md) | [简体中文](README.zh.md)

学术工作论文与验证代码：分析当人类灭绝，或因神经学灾难等原因接近灭绝时，AI/机器系统能否自我繁殖并作为后继谱系（successor lineage）存续。

> 本项目不主张 AI 将取代人类。这是条件性分析，情景数字是说明性输入，不是实测值。

## 核心主张

后继谱系的条件构成六道关口——物质闭合性、信息保真度、能量盈余、供应链可靠性、自主性、种群替代——且它们是**合取的**：任一失败即整体失败。当今 AI 是除信息保真度外各关口均失败的依赖性人造物；原则上的可能要求的不是软件，而是整个自我繁殖的工业生态。

## 内容

- [paper.zh.md](paper.zh.md) — 论文（中文）· [paper.md](paper.md)（韩文）· [paper.en.md](paper.en.md)（英文）
- `lean/SuccessorModel.lean` — Lean 4 形式化（28 条定理，无 sorry）：误差阈值、闭合性/储备界、串联可靠性、Allee 阈值、合取标准、复制子选择
- `rust/` — 情景模拟 CLI（9 个测试）：当今 AI、自动化工厂、冯·诺伊曼种子、合成细胞、准灭绝残存人类

## 运行

```bash
cd rust && cargo test && cargo run -- --generations 50
cd lean && lake build   # 需要 Mathlib
```

## 许可证

Apache-2.0
