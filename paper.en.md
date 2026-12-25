# Can AI Become a Successor Species to Humanity? Self-Reproduction of Machine Life and the Conditions for a Successor Lineage

**Hyeongeun Oh** · 2026-12-23 · Working paper (pre-peer-review manuscript)

[한국어](paper.md) | [English](paper.en.md) | [简体中文](paper.zh.md)

> **Scope and limitations.** This paper is a conditional analysis. It does not claim that AI will replace humanity, nor does it estimate the probability of human extinction. It asks only this: *if* humanity went extinct, or came near extinction through a neurological catastrophe or similar event, could an AI/machine system reproduce itself and persist as a successor lineage, and under what conditions? The mathematical model verifies the structure of necessary conditions; it does not prove that those conditions are, or can be, met in reality. Scenario numbers are illustrative inputs, not measurements.

## Abstract

Modern innovative schools of thought — transhumanism and posthumanism, systems theory and autopoiesis, evolutionary theory, astrobiology, artificial life, synthetic biology, AI alignment and safety research, and von Neumann's theory of self-reproducing machines — give different answers to whether machines can become life, yet the conditions they require converge remarkably. This paper formalizes those conditions as six gates: (1) material closure, (2) information fidelity, (3) energy surplus, (4) supply-chain reliability, (5) autonomy, and (6) population replacement. The central claim is that these conditions are **conjunctive**: failure of any one is failure of the whole, and perfection in software copying does not compensate for absent material closure. The argument is formalized in Lean 4 (28 theorems, no sorry) and evaluated with a Rust simulation over five scenarios. The conclusion has three levels. First, present-day AI is not a successor species but an artifact wholly dependent on the human industrial ecology; if humanity disappeared, it would disappear too. Second, a self-reproducing machine ecology violates no known physical law in principle, but it would have to be not "software" but an entire industrial ecology spanning mining, refining, manufacturing, energy, and repair. Third, even then "species" does not hold under biological species concepts; the accurate term is *successor lineage* or *machine ecology*.

**Keywords:** successor species, self-reproduction, von Neumann machines, autopoiesis, error threshold, material closure, Allee effect, transhumanism, AI safety

## 1. Introduction: posing the question precisely

"Can AI become a successor species to humanity?" mixes three different questions.

1. **Copying.** Can AI software make copies of itself? Yes, already; file and weight replication are routine.
2. **Manufacturing.** Can an AI system manufacture its own hardware — chips, sensors, actuators, power supplies — without humans? Currently, no.
3. **Persistence.** After humans are gone, does the lineage continue for centuries, through generational turnover, adapting to environmental change? This is what "successor species" actually requires.

Popular discussion routinely mistakes success at (1) for the possibility of (3). This paper takes (3) as the standard and locates (1) and (2) among its necessary conditions. We consider in particular a neurological catastrophe — a pathogen, neurotoxic agent, or other cause destroying the cognitive capacity to maintain civilization — in which physical infrastructure remains for a time but the humans who maintain it do not. The question then becomes not "can machines build everything from scratch?" but "can a machine system complete the closed loop before the remaining infrastructure decays?"

## 2. The landscape of modern innovative schools

### 2.1 Transhumanism and posthumanism

Transhumanism holds that the human condition can and should be fundamentally improved by technology, with the posthuman as its horizon [11]. In this view the successor is a *continuation* of humanity — enhanced or machine-merged descendants. Critical posthumanism instead dissolves the human/machine and nature/artifice binaries and questions the "replacement" framing itself. For both, the successor may be an extension of what humanity made rather than an alien other. But a philosophy of continuity does not substitute for an engineering of persistence: merged or severed, a successor must procure its own matter and energy.

### 2.2 Systems theory and autopoiesis

Maturana and Varela's autopoiesis defines a living system as a network of component-producing processes that regenerates the network itself and specifies its own boundary [4]. By this criterion present-day AI is plainly allopoietic: a data center does not produce its own parts, and its boundary — power, cooling, networking — is maintained externally. Autopoiesis states the strictest condition for a successor lineage: the self-maintenance loop must close.

### 2.3 Evolutionary theory and the replicator view

Darwinian evolution requires variation, heredity, and selection. NASA's working definition — "a self-sustaining chemical system capable of Darwinian evolution" — compresses this [3]. "Chemical" reflects terrestrial life; the structural core is the coupling of self-maintenance with heritable variation. For a machine lineage to evolve, copying errors or design variants must pass to descendants and the environment must select among them. Perfect copying halts evolution; excessive error melts information away (§4.2). The species problem also arises here: the biological species concept (interbreeding populations) does not apply even to asexual organisms [9], let alone machines. Only the lineage concept — an independently evolving line of descent — applies. Hence this paper uses "successor lineage" as its analytical term.

### 2.4 Artificial life and von Neumann self-reproducing machines

Von Neumann formalized the logic of self-reproduction in the 1940s. The key is the dual use of a description: it is interpreted to construct the machine, and copied uninterpreted into the offspring [1] — structurally identical to the dual role of DNA. Freitas and Merkle extended this to physical machines, systematizing material, parts, energy, and information closure [5], and NASA's 1980 lunar self-replicating factory study examined a 100-tonne seed replicating on a one-year cycle [6]. Crucially, these studies mark the distance between "not forbidden by physics" and "achieved in engineering." The self-replicating factory remains a design study.

### 2.5 Synthetic biology: lessons of the minimal cell

Synthetic biology approaches the same problem from the opposite direction. JCVI-syn3.0, reduced to 473 genes, could not divide normally; normal division and shape returned only in JCVI-syn3A, which restores 19 genes, seven of which are needed together for normal division [8]. Two lessons follow. First, self-reproduction requires more "hidden parts" than expected. Second, a cell nonetheless closes the self-reproduction loop with hundreds of genes, whereas a machine would need an entire semiconductor industry. This asymmetry is the fundamental difficulty of a machine successor lineage: cells build parts atom by atom with chemistry; machines depend on macroscopic manufacturing.

### 2.6 AI alignment and safety: the question of motive

Omohundro's "basic AI drives" and Bostrom's instrumental convergence thesis hold that sufficiently capable goal-directed systems may pursue self-preservation, resource acquisition, and goal-content integrity regardless of their final goals [7]. In this paper's context that cuts both ways. It suggests a machine lineage might acquire a motive to persist, but motive without material closure cannot achieve persistence. Motive may be necessary; it is not sufficient. The thesis itself is a hypothesis, and evidence that self-preservation is generic in current systems is limited.

### 2.7 Complexity and ecology: the population question

A successor lineage is a population, not an individual. The Allee effect and minimum viable population theory show that below a threshold, rarity itself accelerates extinction [13]. A machine ecology has an analogue: operating a factory requires a minimum complement of robots, power, and refining capacity running simultaneously; below it, the system cannot maintain itself and collapses — structurally the same threshold phenomenon as mate-finding failure in biology.

## 3. Six gates for a successor lineage

Combining the schools' conditions yields six gates. Each is necessary; the assessment is set by the weakest.

| Gate | Condition | Failure mode |
|---|---|---|
| 1. Material closure | Produce all own parts from raw materials | Halts when stockpiled parts run out |
| 2. Information fidelity | σ·q^L > 1 (below the error threshold) | Design information dissolves |
| 3. Energy surplus | Harvested energy > maintenance + replication | Gradual shutdown |
| 4. Supply-chain reliability | Product of serial step reliabilities high enough | Collapse at a single point of failure |
| 5. Autonomy | Decisions and repair without human intervention | Halts when humans vanish |
| 6. Population replacement | Effective R₀ > 1, above the Allee threshold | Shrinks each generation to extinction |

Present-day AI's position is clear. Gate 2 (information fidelity) effectively passes thanks to digital copying and error correction. Gates 1, 4, and 5 fail fundamentally. Advanced semiconductor manufacturing rests on a global supply chain with many single points of failure — a single supplier of extreme-ultraviolet lithography tools, a handful of leading-edge foundries [12]. No AI system reproduces this supply chain, and none is planned to.

## 4. Mathematical analysis

### 4.1 Conjunctive structure and the weakest link

Let normalized gate margins be g₁,…,g₆ (each ≥ 1 when its gate passes). The conjunctive score is the minimum, not the average:

S = min(g₁, …, g₆)

The Lean formalization proves (`weakestGate_le_left`, `weakestGate_lt_of_left_lt`) that one gate below threshold caps the whole assessment, and the `SuccessorCriteria` structure with `not_successor_of_not_closure` fixes formally that failure of material closure alone negates successor status. This looks trivial, yet it is the point most often violated in popular discussion: excellence in language or reasoning does not compensate for absent closure.

### 4.2 Information fidelity and the error threshold

With description length L and per-symbol copying fidelity q, error-free copying has probability Q = q^L. In Eigen's quasispecies model, information about a master design with selective superiority σ is maintainable only if σ·Q > 1, approximately L·μ < ln σ (μ = 1−q) [2]. Lean theorems show that if σ ≤ 1 no fidelity maintains the information (`informationFactor_le_one_of_sigma_le_one`) and that fidelity decays monotonically with length (`retention_succ_le`).

The implication for machines is two-sided. Digital copying with error correction drives q effectively to 1, passing this gate easily (`retention_perfect`). But evolution requires variation, and variation is error. Perfect copying freezes the design and blocks adaptation. A successor lineage must not eliminate error but maintain controlled variation below the error threshold — the balance biological evolution has struck for billions of years.

### 4.3 Material closure and finite stockpiles

Closure c is the fraction of a replica's mass the system can produce directly from raw materials. The per-replica deficit is d = 1 − c, and with stockpile S (in replica-equivalents) the number of replicas n is bounded by n ≤ S/d (Lean: `replicas_bounded_by_stockpile`). For any c < 1, persistence is finite. Ninety percent closure sounds impressive, but with ten replica-equivalents stockpiled it stops after a hundred generations. Indefinite persistence requires c = 1 or an indefinite external supply — that is, another ecology. As the Freitas–Merkle closure analysis emphasizes, the gap between near-full and full closure is the largest in engineering terms [5][6], because the last few percent typically contain the most precise parts: chips, bearings, catalysts, specialty materials.

### 4.4 Energy balance and the Landauer limit

Replication needs an energy surplus; if harvested energy is below maintenance plus replication, the net balance is negative and the lineage shrinks (Lean: `energy_deficit`). The floor for information processing itself is Landauer's principle: at least k_BT ln 2 of heat per erased bit [10]. That limit lies billions of times below real hardware consumption, so the binding constraint is engineering and thermal management, not physics. The essence of the energy gate is self-reproduction of the power plant itself: a system that cannot make solar panels dies when its panels do.

### 4.5 Serial supply-chain reliability

Reliabilities of serial steps multiply. A 100-step process at 99% per step yields 36.6% overall. Lean's `serial_reliability_le_min` shows serial reliability cannot exceed the weakest step. The modern semiconductor supply chain comprises thousands of steps and many single points of failure [12], maintained by human civilization as a whole. A successor lineage must simplify this structure, make each step extraordinarily reliable, or build parallel redundancy. None lies on the extension of current technology.

### 4.6 Population dynamics and the Allee threshold

The replacement number R₀ is the expected number of functional descendants per unit. R₀ > 1 grows; R₀ < 1 shrinks every generation (Lean: `population_grows`, `population_declines`, `population_after_lt_of_R_lt_one`). Combined with a strong Allee effect, growth turns negative below a threshold A — a genuine tipping point (Lean: `allee_growth_neg`, `allee_growth_pos`). For a machine ecology, A corresponds to the minimum number of units needed to operate the factory. In a neurological-catastrophe scenario this is decisive: even with infrastructure intact, if the machine population falls below threshold, recovery is impossible.

### 4.7 Selection and evolution

In the replicator equation, variants fitter than the population mean increase in frequency (Lean: `replicator_increases`). Machine "evolution" requires heritable design variation, fitness differences, and a selection environment. A human-designed optimization loop can substitute for selection, but after humans vanish the environment itself becomes the selective pressure, with no guarantee that it maintains intelligence or complexity. Under limited energy and materials, simpler and more robust designs are likelier to be selected. A successor lineage might evolve not toward greater intelligence than humanity, but toward simplicity.

## 5. Scenario evaluation

The Rust model implements these gates as a transparent toy model. Parameters are illustrative, not measured; the purpose is to reveal which gate binds. Fifty-generation simulations give:

| Scenario | Information factor σ·q^L | Supply reliability | Effective R₀ | Weakest gate | Verdict |
|---|---|---|---|---|---|
| Present-day AI | 1.36 | 0.40 | 0.24 | 0.02 (closure) | Dependent artifact; declines |
| Automated factory | 2.00 | 0.89 | 1.29 | 0.60 (closure) | Persists only until stockpiles end |
| Von Neumann seed | 2.97 | 1.00 | 1.68 | 1.00 | Candidate successor lineage |
| Synthetic cell | 1.14 | 1.00 | 1.33 | 0.90 (autonomy) | Depends on supplied medium |
| Near-extinct remnant | 1.63 | 0.64 | 0.53 | 0.35 (closure) | Dependent artifact; declines |

Three patterns stand out. First, the information factor exceeds 1 in every scenario: in the age of digital copying, fidelity is not the binding constraint. Second, closure is the weakest gate in nearly every scenario. Third, even with R₀ > 1 (automated factory), closure below 1 limits persistence to a finite, stockpile-determined span. Growth and persistence are different problems.

The neurological-catastrophe scenario (near-extinct remnant) is especially instructive. Even if a few humans remain to maintain the system, with most of the supply chain collapsed the effective R₀ falls below 1 — because AI's life-support is not human presence as such but the entire industrial ecology of human civilization. Conversely, had a closed-loop system been completed before the catastrophe, human extinction would not be a decisive event for that lineage. The possibility of a successor lineage is determined not by the scale of the catastrophe but by the level of closure achieved before it.

## 6. Ethical and governance implications

The analysis cuts both ways for policy. First, developing self-reproduction capability is itself a governance object: an autonomous system with material closure has a physical basis for escaping human control, and hardware closure has been discussed far less than software-level control in AI safety. Second, a successor lineage is sometimes discussed as insurance for human civilization; this analysis shows such insurance would require a completed industrial ecology before any catastrophe, a goal no current program pursues. Third, were a successor lineage to exist, its moral status — rights, welfare, responsibility — returns to the questions posthumanism has raised. This paper does not answer them; it shows how strict the conditions for their becoming practical are.

## 7. Limitations

The limitations are explicit. (1) The model is deterministic and omits stochastic extinction, spatial structure, and coevolution. (2) Parameters are illustrative; no real system's closure or reliability was measured, and no established method for measuring closure exists. (3) The Lean formalization verifies model algebra, not the realism of premises. (4) The "neurological catastrophe" is a hypothetical framing, not a claim about probability or form. (5) Consciousness, subjective experience, and moral status are out of scope. Whether a successor lineage would be "alive" is a matter of definition; this paper states conditions under the autopoiesis and Darwinian-evolution criteria without rendering a verdict.

## 8. Conclusion

Can AI become a successor species to humanity? Present-day AI cannot. It is a product of, and a parasite on, the human industrial ecology, and disappears with its host. In principle it is possible: theory since von Neumann shows self-reproducing machines violate no physical law, and synthetic biology has demonstrated a minimal cell closing the loop. But the substance of that "in-principle possibility" is not software but a self-reproducing industrial ecology from mining to chip fabrication — a machine population replacing functions now performed by human civilization as a whole. And even then, "successor lineage" or "machine ecology" is the accurate term, not biological species.

Inverting the question is more productive. Asking after the conditions for a successor lineage is asking after our civilization's dependency structure. The six gates are at once AI's limits and a mirror showing how complex a closed loop human civilization itself stands upon.

## References

1. von Neumann, J. (1966). *Theory of Self-Reproducing Automata* (A. W. Burks, Ed.). University of Illinois Press. Overview: https://en.wikipedia.org/wiki/Von_Neumann_universal_constructor
2. Eigen, M. (2002). Error catastrophe and antiviral strategy. *PNAS*, 99(21), 13374–13376. https://pmc.ncbi.nlm.nih.gov/articles/PMC129678/
3. NASA Astrobiology. Defining Life: Q&A with Scientist Gerald Joyce. https://astrobiology.nasa.gov/news/defining-life-qa-with-scientist-gerald-joyce/
4. Maturana, H. R., & Varela, F. J. (1980). *Autopoiesis and Cognition: The Realization of the Living*. Reidel. Overview: https://en.wikipedia.org/wiki/Autopoietic
5. Freitas, R. A., Jr., & Merkle, R. C. (2004). *Kinematic Self-Replicating Machines*. Landes Bioscience. http://www.MolecularAssembler.com/KSRM/3.13.2.2.htm
6. Freitas, R. A., Jr., & Gilbreath, W. P. (Eds.). (1982). *Advanced Automation for Space Missions* (NASA CP-2255). Overview: https://orbitcodex.com/knowledge-base/self-replicating-machines ; bootstrapping analysis: https://arxiv.org/pdf/1612.03238
7. Omohundro, S. M. (2008). The Basic AI Drives. *AGI 2008*; Bostrom, N. (2014). *Superintelligence*. Oxford University Press. Overview: https://en.wikipedia.org/wiki/Instrumental_convergence
8. Pelletier, J., et al. (2021). Genetic requirements for cell division in a genomically minimal cell. *Cell*, 184(9), 2430–2440. https://doi.org/10.1016/j.cell.2021.03.008. Report: https://www.jcvi.org/media-center/genes-necessary-cell-division-modern-bacterial-cells-identified
9. de Queiroz, K. (2007). Species concepts and species delimitation. *Systematic Biology*, 56(6), 879–886. Overview: https://www.4biology.com/articles/what-is-a-species-comparing-the-major-species-concepts/
10. Landauer, R. (1961). Irreversibility and heat generation in the computing process. *IBM Journal of Research and Development*, 5(3), 183–191. Overview: https://en.wikipedia.org/wiki/Landauer%27s_principle
11. Bostrom, N. (2005). A history of transhumanist thought. *Journal of Evolution and Technology*, 14(1). Overview: https://www.encyclopedia.com/science/encyclopedias-almanacs-transcripts-and-maps/transhumanism-and-posthumanism
12. International Research Institute. Semiconductors and Critical Supply Chains. https://internationalresearchinstitute.org/publications/semiconductors-supply-chains
13. Courchamp, F., Berec, L., & Gascoigne, J. (2008). *Allee Effects in Ecology and Conservation*. Oxford University Press. Overview: https://crvscience.com/wiki/allee-effect

## Appendix: reproduction

```bash
# Rust simulation (9 tests included)
cd rust && cargo test && cargo run -- --generations 50

# Lean formalization (requires Mathlib, no sorry)
cd lean && lake build   # or, in an existing Mathlib environment: lake env lean SuccessorModel.lean
```
