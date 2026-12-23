import Mathlib.Tactic
import Mathlib.Analysis.SpecialFunctions.Log.Basic
import Mathlib.Analysis.SpecialFunctions.Exp

/-!
# SuccessorModel

Lean formalization of the algebraic core of
"AI는 인류의 대체종이 될 수 있는가" (Can AI Become a Successor Species to
Humanity?).

## Scope caveat

This file verifies only the *algebra* of the model: threshold signs,
monotonicity, and bounds that follow from the stated formulas. It does
**not** prove that any real AI system satisfies the premises, that a
self-replicating machine ecology is engineerable, or that machine lineages
would be alive or a species in any biological sense. Those are empirical
and conceptual questions treated in the paper, not here.
-/

namespace SuccessorModel

/-- Probability that a description of `L` symbols is copied without error
when each symbol is copied correctly with probability `q`: `Q = q^L`. -/
noncomputable def retention (q : ℝ) (L : ℕ) : ℝ := q ^ L

/-- Eigen-style information factor: selective superiority `σ` times the
error-free copying probability. Heritable information is maintainable in
the single-peak quasispecies model only when this exceeds `1`. -/
noncomputable def informationFactor (σ q : ℝ) (L : ℕ) : ℝ := σ * retention q L

/-- Material deficit per replica when closure is `c` (fraction of a replica
the system can produce itself from raw environmental inputs). -/
noncomputable def closureDeficit (c : ℝ) : ℝ := 1 - c

/-- Population after `n` generations at constant replacement number `R`. -/
noncomputable def populationAfter (R N : ℝ) (n : ℕ) : ℝ := R ^ n * N

/-- Weakest-gate (conjunctive) score of two normalized gate margins. -/
noncomputable def weakestGate (a b : ℝ) : ℝ := min a b

/-- Landauer minimum heat dissipated per erased bit, `E = k_B · T · ln 2`. -/
noncomputable def landauerEnergy (kB T : ℝ) : ℝ := kB * T * Real.log 2

/-! ## Information fidelity -/

theorem retention_nonneg {q : ℝ} (hq : 0 ≤ q) (L : ℕ) : 0 ≤ retention q L :=
  pow_nonneg hq L

theorem retention_le_one {q : ℝ} (h0 : 0 ≤ q) (h1 : q ≤ 1) (L : ℕ) :
    retention q L ≤ 1 :=
  pow_le_one₀ h0 h1

/-- Longer descriptions are copied less faithfully, all else equal. -/
theorem retention_succ_le {q : ℝ} (h0 : 0 ≤ q) (h1 : q ≤ 1) (L : ℕ) :
    retention q (L + 1) ≤ retention q L := by
  unfold retention
  rw [pow_succ]
  have h := pow_nonneg h0 L
  nlinarith [h, h1, mul_nonneg h (by linarith : (0:ℝ) ≤ 1 - q)]

/-- The information factor can never exceed the selective superiority. -/
theorem informationFactor_le {σ q : ℝ} (hσ : 0 ≤ σ) (h0 : 0 ≤ q) (h1 : q ≤ 1)
    (L : ℕ) : informationFactor σ q L ≤ σ := by
  unfold informationFactor
  have h := retention_le_one h0 h1 L
  nlinarith [mul_le_mul_of_nonneg_left h hσ]

/-- If selective superiority does not exceed 1, no copying fidelity can
maintain the information: the error threshold is crossed for every `L`. -/
theorem informationFactor_le_one_of_sigma_le_one {σ q : ℝ} (hσ0 : 0 ≤ σ)
    (hσ1 : σ ≤ 1) (h0 : 0 ≤ q) (h1 : q ≤ 1) (L : ℕ) :
    informationFactor σ q L ≤ 1 :=
  le_trans (informationFactor_le hσ0 h0 h1 L) hσ1

/-- Perfect copying (`q = 1`) preserves the description exactly, at any
length. Digital copying with error correction approximates this regime,
which is why information fidelity is not the binding gate for software. -/
theorem retention_perfect (L : ℕ) : retention 1 L = 1 := by
  unfold retention; exact one_pow L

/-- Exponential form of the error threshold: with per-symbol error rate
`μ`, retention is bounded by `exp (-L·μ)`-style decay; here we record that
`exp (-x) ≤ 1` for `x ≥ 0` and is strictly decreasing in the mutation load. -/
theorem exp_neg_le_one {x : ℝ} (hx : 0 ≤ x) : Real.exp (-x) ≤ 1 := by
  rw [Real.exp_le_one_iff]; linarith

theorem exp_neg_strictAnti {x y : ℝ} (h : x < y) :
    Real.exp (-y) < Real.exp (-x) :=
  Real.exp_strictMono (by linarith)

/-! ## Material closure and finite stockpiles -/

theorem closureDeficit_eq_zero_iff {c : ℝ} : closureDeficit c = 0 ↔ c = 1 := by
  unfold closureDeficit; constructor <;> intro h <;> linarith

theorem closureDeficit_pos_of_lt_one {c : ℝ} (h : c < 1) :
    0 < closureDeficit c := by
  unfold closureDeficit; linarith

/-- Partial closure plus a finite stockpile supports only finitely many
replicas: if each of `n` replicas consumes deficit `d > 0` of stockpile
`S`, then `n ≤ S / d`. Indefinite persistence therefore requires either
full closure or an indefinite external supply. -/
theorem replicas_bounded_by_stockpile {n S d : ℝ} (hd : 0 < d)
    (h : n * d ≤ S) : n ≤ S / d := by
  rw [le_div_iff₀ hd]; linarith [mul_comm n d ▸ h]

/-! ## Serial supply chains -/

/-- A serial chain is no more reliable than its weakest step. -/
theorem serial_reliability_le {p q : ℝ} (hp : 0 ≤ p) (_hq0 : 0 ≤ q)
    (hq1 : q ≤ 1) : p * q ≤ p := by
  nlinarith [mul_nonneg hp (by linarith : (0:ℝ) ≤ 1 - q)]

theorem serial_reliability_le_min {p q : ℝ} (hp0 : 0 ≤ p) (hp1 : p ≤ 1)
    (hq0 : 0 ≤ q) (hq1 : q ≤ 1) : p * q ≤ min p q :=
  le_min (serial_reliability_le hp0 hq0 hq1)
    (by rw [mul_comm]; exact serial_reliability_le hq0 hp0 hp1)

/-! ## Population replacement -/

theorem population_grows {R N : ℝ} (hR : 1 < R) (hN : 0 < N) :
    N < populationAfter R N 1 := by
  unfold populationAfter; simp; nlinarith

theorem population_declines {R N : ℝ} (_hR0 : 0 ≤ R) (hR1 : R < 1)
    (hN : 0 < N) : populationAfter R N 1 < N := by
  unfold populationAfter; simp; nlinarith

/-- At or above replacement (`R ≥ 1`) the population never falls below its
initial size in this deterministic model. -/
theorem population_after_ge_of_R_ge_one {R N : ℝ} (hR : 1 ≤ R) (hN : 0 ≤ N)
    (n : ℕ) : N ≤ populationAfter R N n := by
  unfold populationAfter
  have h : (1:ℝ) ≤ R ^ n := one_le_pow₀ hR
  nlinarith [mul_le_mul_of_nonneg_right h hN]

/-- Below replacement (`R < 1`) every generation is smaller than the last,
so no positive population is a fixed point of the dynamics. -/
theorem population_after_lt_of_R_lt_one {R N : ℝ} (hR0 : 0 ≤ R) (hR1 : R < 1)
    (hN : 0 < N) (n : ℕ) (hn : 0 < n) : populationAfter R N n < N := by
  unfold populationAfter
  have h : R ^ n < 1 := pow_lt_one₀ hR0 hR1 (Nat.pos_iff_ne_zero.mp hn)
  nlinarith [mul_lt_mul_of_pos_right h hN]

/-! ## Allee threshold -/

/-- Strong Allee growth term `r·N·(N-A)·(1-N/K)` is negative below the
threshold `A` (and below carrying capacity `K`): rarity itself drives
decline, e.g. too few units to operate a factory ecology. -/
theorem allee_growth_neg {r N A K : ℝ} (hr : 0 < r) (hN : 0 < N)
    (hA : N < A) (hK : N < K) (hK0 : 0 < K) :
    r * N * (N - A) * (1 - N / K) < 0 := by
  have h1 : N - A < 0 := by linarith
  have h2 : (0:ℝ) < 1 - N / K := by
    rw [sub_pos, div_lt_one hK0]; exact hK
  have h3 : r * N * (N - A) < 0 :=
    mul_neg_of_pos_of_neg (mul_pos hr hN) h1
  exact mul_neg_of_neg_of_pos h3 h2

/-- Between the Allee threshold and carrying capacity the same term is
positive: the threshold is a genuine tipping point, not a gradient. -/
theorem allee_growth_pos {r N A K : ℝ} (hr : 0 < r) (hN : 0 < N)
    (hA : A < N) (hK : N < K) (hK0 : 0 < K) :
    0 < r * N * (N - A) * (1 - N / K) := by
  have h2 : (0:ℝ) < 1 - N / K := by
    rw [sub_pos, div_lt_one hK0]; exact hK
  positivity

/-! ## Energy balance -/

/-- If harvested power does not cover maintenance plus replication, the
net energy balance is negative and replication cannot be sustained from
the system's own throughput. -/
theorem energy_deficit {harvest maintenance replication : ℝ}
    (h : harvest < maintenance + replication) :
    harvest - maintenance - replication < 0 := by linarith

theorem landauer_pos {kB T : ℝ} (hk : 0 < kB) (hT : 0 < T) :
    0 < landauerEnergy kB T := by
  unfold landauerEnergy
  have h : 0 < Real.log 2 := Real.log_pos (by norm_num)
  positivity

/-! ## Conjunctive (weakest-gate) criteria -/

theorem weakestGate_le_left (a b : ℝ) : weakestGate a b ≤ a := min_le_left a b

theorem weakestGate_le_right (a b : ℝ) : weakestGate a b ≤ b := min_le_right a b

/-- A single failing gate caps the whole assessment: excellence in
software copying cannot compensate for absent material closure. -/
theorem weakestGate_lt_of_left_lt {a b t : ℝ} (h : a < t) :
    weakestGate a b < t :=
  lt_of_le_of_lt (weakestGate_le_left a b) h

/-- The successor criteria as a conjunction. Each field is a necessary
condition; the structure makes explicit that no subset suffices. -/
structure SuccessorCriteria where
  materialClosure : Prop
  informationFidelity : Prop
  energySurplus : Prop
  supplyReliability : Prop
  autonomy : Prop
  replacement : Prop

/-- A candidate successor lineage must satisfy every criterion. -/
def IsSuccessor (c : SuccessorCriteria) : Prop :=
  c.materialClosure ∧ c.informationFidelity ∧ c.energySurplus ∧
  c.supplyReliability ∧ c.autonomy ∧ c.replacement

theorem successor_requires_closure {c : SuccessorCriteria}
    (h : IsSuccessor c) : c.materialClosure := h.1

theorem successor_requires_replacement {c : SuccessorCriteria}
    (h : IsSuccessor c) : c.replacement := h.2.2.2.2.2

/-- Failure of any single criterion — here material closure — rules out
successor status regardless of the others. -/
theorem not_successor_of_not_closure {c : SuccessorCriteria}
    (h : ¬ c.materialClosure) : ¬ IsSuccessor c :=
  fun hs => h (successor_requires_closure hs)

/-! ## Selection -/

/-- Replicator update: a variant whose fitness exceeds the population mean
increases in frequency. This is the formal core of "evolution" claims for
machine lineages; it requires heritable variation, not merely copying. -/
theorem replicator_increases {x w wbar : ℝ} (hx : 0 < x) (hw : 0 < wbar)
    (h : wbar < w) : x < x * w / wbar := by
  rw [lt_div_iff₀ hw]
  nlinarith [mul_lt_mul_of_pos_left h hx]

end SuccessorModel
