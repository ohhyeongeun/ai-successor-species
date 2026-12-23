//! A deliberately small, transparent model of the conditions under which a
//! machine lineage could persist without human maintenance.
//!
//! The model is *conjunctive*: a candidate successor lineage must pass every
//! gate (material closure, information fidelity, energy surplus, supply-chain
//! reliability, autonomy, and population replacement). The headline score is
//! therefore the weakest gate, not an average. All parameters are
//! illustrative scenario inputs, not measurements of any real AI system.

/// Scenario parameters. Fractions are in `[0, 1]` unless noted otherwise.
#[derive(Debug, Clone)]
pub struct Params {
    pub name: &'static str,
    /// Fraction of a replica's mass/parts the system can produce itself from
    /// raw environmental inputs. 1.0 = full material closure.
    pub material_closure: f64,
    /// Per-symbol copying fidelity of the heritable description.
    pub symbol_fidelity: f64,
    /// Length (symbols) of the heritable description that must be copied.
    pub description_length: f64,
    /// Selective superiority of the master design over degraded variants
    /// (Eigen's sigma). Must exceed 1 for information to be maintainable.
    pub selective_superiority: f64,
    /// Usable energy harvested per generation, in units of the energy needed
    /// for maintenance + one replication attempt. >1 means surplus.
    pub energy_ratio: f64,
    /// Reliability of each serially required supply/process step.
    pub supply_steps: Vec<f64>,
    /// Fraction of decisions/maintenance actions taken without humans.
    pub autonomy: f64,
    /// Expected functional offspring per unit per generation before losses.
    pub gross_offspring: f64,
    /// Per-generation death/failure probability of a unit.
    pub mortality: f64,
    /// Stockpile of non-reproducible parts, in replica-equivalents.
    pub stockpile_replicas: f64,
    /// Initial population of units.
    pub initial_population: f64,
    /// Carrying capacity imposed by energy/material throughput.
    pub carrying_capacity: f64,
    /// Strong Allee threshold: below this population, per-capita growth is
    /// negative (too few units to run the industrial ecology).
    pub allee_threshold: f64,
}

#[derive(Debug, Clone)]
pub struct Assessment {
    pub name: &'static str,
    /// Probability a copied description is error-free: q^L.
    pub retention: f64,
    /// sigma * q^L. Information is maintainable only if this exceeds 1.
    pub information_factor: f64,
    /// Eigen error-threshold margin: ln(sigma) - L*mu, mu = 1-q.
    pub error_margin: f64,
    /// Product of serial supply-step reliabilities.
    pub supply_reliability: f64,
    /// Effective replacement number after fidelity/supply/energy losses.
    pub effective_r0: f64,
    /// Generations supportable from stockpile if closure < 1 (inf if full).
    pub stockpile_generations: f64,
    /// Weakest-gate score in [0, 1]-ish scale; >= 1 means every gate passes.
    pub weakest_gate: f64,
    pub verdict: &'static str,
    pub population_after: f64,
    pub extinct: bool,
}

impl Params {
    pub fn retention(&self) -> f64 {
        self.symbol_fidelity.powf(self.description_length)
    }

    pub fn information_factor(&self) -> f64 {
        self.selective_superiority * self.retention()
    }

    pub fn error_margin(&self) -> f64 {
        self.selective_superiority.ln()
            - self.description_length * (1.0 - self.symbol_fidelity)
    }

    pub fn supply_reliability(&self) -> f64 {
        self.supply_steps.iter().product()
    }

    /// Offspring that are functional, supplied, and energetically affordable,
    /// net of mortality. This is the model's replacement number R0.
    pub fn effective_r0(&self) -> f64 {
        let energy_factor = self.energy_ratio.min(1.0);
        self.gross_offspring
            * self.retention()
            * self.supply_reliability()
            * energy_factor
            * (1.0 - self.mortality)
    }

    /// If closure is incomplete, each replica consumes
    /// `(1 - closure)` replica-equivalents of stockpiled parts, so a finite
    /// stockpile supports only finitely many replicas.
    pub fn stockpile_generations(&self) -> f64 {
        let deficit = 1.0 - self.material_closure;
        if deficit <= 0.0 {
            f64::INFINITY
        } else {
            self.stockpile_replicas / deficit
        }
    }

    /// Normalized gate margins; each is >= 1 exactly when that gate passes.
    pub fn gates(&self) -> [(&'static str, f64); 6] {
        [
            // Full closure is required for indefinite persistence; partial
            // closure is scored by how close it is, but only 1.0 passes.
            ("material_closure", self.material_closure),
            ("information", self.information_factor()),
            ("energy", self.energy_ratio),
            // Serial reliability must be high; 0.99 is the pass mark.
            ("supply_chain", self.supply_reliability() / 0.99),
            ("autonomy", self.autonomy),
            ("replacement_r0", self.effective_r0()),
        ]
    }

    pub fn weakest_gate(&self) -> f64 {
        self.gates()
            .iter()
            .map(|(_, v)| *v)
            .fold(f64::INFINITY, f64::min)
    }

    /// Deterministic discrete-generation population dynamics with a strong
    /// Allee effect and logistic carrying capacity. The per-generation log
    /// growth rate is
    ///   g = ln(R0) * ((N-A)/(N+A)) * clamp(1-N/K, -1, 1) - max(0, -ln R0)
    /// Below the Allee threshold A the first term is negative when R0 > 1
    /// (too few units to operate the industrial ecology), and the final
    /// term guarantees decline whenever R0 < 1 at any density.
    pub fn simulate(&self, generations: u32) -> (f64, bool) {
        let mut n = self.initial_population;
        let ln_r0 = self.effective_r0().max(1e-12).ln();
        for _ in 0..generations {
            if n < 1.0 {
                return (0.0, true);
            }
            let allee_factor = if self.allee_threshold > 0.0 {
                (n - self.allee_threshold) / (n + self.allee_threshold)
            } else {
                1.0
            };
            let logistic = (1.0 - n / self.carrying_capacity).clamp(-1.0, 1.0);
            let g = ln_r0 * allee_factor * logistic - (-ln_r0).max(0.0);
            n *= g.exp();
            if !n.is_finite() {
                n = self.carrying_capacity;
            }
        }
        (n, n < 1.0)
    }

    pub fn assess(&self, generations: u32) -> Assessment {
        let weakest = self.weakest_gate();
        let (population_after, extinct) = self.simulate(generations);
        let verdict = if extinct || self.effective_r0() < 1.0 {
            "dependent artifact: lineage declines without external support"
        } else if weakest < 1.0 {
            "persistent only while stockpiles/support last: not a successor lineage"
        } else {
            "candidate successor lineage: all model gates pass"
        };
        Assessment {
            name: self.name,
            retention: self.retention(),
            information_factor: self.information_factor(),
            error_margin: self.error_margin(),
            supply_reliability: self.supply_reliability(),
            effective_r0: self.effective_r0(),
            stockpile_generations: self.stockpile_generations(),
            weakest_gate: weakest,
            verdict,
            population_after,
            extinct,
        }
    }
}

/// Illustrative scenarios. Numbers are order-of-magnitude teaching inputs,
/// chosen to expose which gate binds; they are not empirical estimates.
pub fn scenarios() -> Vec<Params> {
    vec![
        Params {
            name: "present-day-ai",
            material_closure: 0.02,
            symbol_fidelity: 1.0 - 1e-12,
            description_length: 1e11,
            selective_superiority: 1.5,
            energy_ratio: 0.7,
            supply_steps: vec![0.98, 0.95, 0.9, 0.85, 0.8, 0.7],
            autonomy: 0.3,
            gross_offspring: 1.2,
            mortality: 0.2,
            stockpile_replicas: 5.0,
            initial_population: 10_000.0,
            carrying_capacity: 100_000.0,
            allee_threshold: 500.0,
        },
        Params {
            name: "automated-factory",
            material_closure: 0.6,
            symbol_fidelity: 1.0 - 1e-12,
            description_length: 1e9,
            selective_superiority: 2.0,
            energy_ratio: 1.1,
            supply_steps: vec![0.99, 0.98, 0.97, 0.95],
            autonomy: 0.8,
            gross_offspring: 1.6,
            mortality: 0.1,
            stockpile_replicas: 50.0,
            initial_population: 200.0,
            carrying_capacity: 5_000.0,
            allee_threshold: 50.0,
        },
        Params {
            name: "von-neumann-seed",
            material_closure: 1.0,
            symbol_fidelity: 1.0 - 1e-10,
            description_length: 1e8,
            selective_superiority: 3.0,
            energy_ratio: 1.4,
            supply_steps: vec![0.999, 0.999, 0.998],
            autonomy: 1.0,
            gross_offspring: 2.0,
            mortality: 0.15,
            stockpile_replicas: 0.0,
            initial_population: 100.0,
            carrying_capacity: 1_000_000.0,
            allee_threshold: 10.0,
        },
        Params {
            name: "synthetic-cell",
            material_closure: 0.99,
            symbol_fidelity: 1.0 - 1e-7,
            description_length: 5.3e5,
            selective_superiority: 1.2,
            energy_ratio: 1.05,
            supply_steps: vec![0.999, 0.999],
            autonomy: 0.9,
            gross_offspring: 2.0,
            mortality: 0.3,
            stockpile_replicas: 1000.0,
            initial_population: 1e6,
            carrying_capacity: 1e12,
            allee_threshold: 1.0,
        },
        Params {
            name: "near-extinct-remnant",
            // Humans survive in small numbers and still maintain the system:
            // autonomy and closure are effectively subsidized.
            material_closure: 0.35,
            symbol_fidelity: 1.0 - 1e-11,
            description_length: 1e10,
            selective_superiority: 1.8,
            energy_ratio: 0.95,
            supply_steps: vec![0.97, 0.93, 0.88, 0.8],
            autonomy: 0.55,
            gross_offspring: 1.3,
            mortality: 0.25,
            stockpile_replicas: 20.0,
            initial_population: 1_000.0,
            carrying_capacity: 20_000.0,
            allee_threshold: 200.0,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Params {
        scenarios().into_iter().nth(2).unwrap() // von-neumann-seed
    }

    #[test]
    fn retention_decays_with_length() {
        let mut p = base();
        p.symbol_fidelity = 0.999;
        p.description_length = 10.0;
        let short = p.retention();
        p.description_length = 1000.0;
        assert!(p.retention() < short);
        assert!(short <= 1.0);
    }

    #[test]
    fn error_threshold_crossing() {
        let mut p = base();
        p.symbol_fidelity = 0.99;
        p.selective_superiority = 2.0;
        p.description_length = 10.0;
        assert!(p.information_factor() > 1.0);
        p.description_length = 10_000.0;
        assert!(p.information_factor() < 1.0);
        assert!(p.error_margin() < 0.0);
    }

    #[test]
    fn partial_closure_exhausts_stockpile() {
        let mut p = base();
        p.material_closure = 0.9;
        p.stockpile_replicas = 10.0;
        assert!((p.stockpile_generations() - 100.0).abs() < 1e-9);
        p.material_closure = 1.0;
        assert!(p.stockpile_generations().is_infinite());
    }

    #[test]
    fn serial_reliability_below_weakest_step() {
        let mut p = base();
        p.supply_steps = vec![0.99, 0.9, 0.99];
        assert!(p.supply_reliability() <= 0.9);
    }

    #[test]
    fn weakest_gate_is_minimum() {
        let p = base();
        let min = p.gates().iter().map(|(_, v)| *v).fold(f64::INFINITY, f64::min);
        assert_eq!(p.weakest_gate(), min);
    }

    #[test]
    fn present_day_ai_is_dependent() {
        let p = &scenarios()[0];
        let a = p.assess(50);
        assert!(a.weakest_gate < 1.0);
        assert!(a.verdict.contains("dependent") || a.verdict.contains("stockpiles"));
    }

    #[test]
    fn von_neumann_seed_passes_all_gates() {
        let a = base().assess(50);
        assert!(a.weakest_gate >= 1.0, "weakest={}", a.weakest_gate);
        assert!(!a.extinct);
    }

    #[test]
    fn below_allee_threshold_collapses() {
        let mut p = base();
        p.initial_population = 5.0; // below threshold 10
        let (_, extinct) = p.simulate(200);
        assert!(extinct);
    }

    #[test]
    fn energy_deficit_reduces_r0() {
        let mut p = base();
        let full = p.effective_r0();
        p.energy_ratio = 0.5;
        assert!(p.effective_r0() < full);
    }
}
