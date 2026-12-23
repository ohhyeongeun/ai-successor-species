use ai_successor_species::scenarios;
use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let generations: u32 = args
        .iter()
        .position(|a| a == "--generations")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(50);
    let filter: Option<&str> = args.iter().map(|s| s.as_str()).find(|s| !s.starts_with("--") && s.parse::<u32>().is_err());

    println!("AI successor-species toy model (illustrative parameters, not measurements)");
    println!("generations simulated: {generations}\n");
    for p in scenarios() {
        if let Some(f) = filter {
            if p.name != f {
                continue;
            }
        }
        let a = p.assess(generations);
        println!("== {} ==", a.name);
        println!("  description retention q^L     : {:.6}", a.retention);
        println!("  information factor sigma*q^L  : {:.4}  (must exceed 1)", a.information_factor);
        println!("  Eigen error margin ln(s)-L*mu : {:.4}  (must exceed 0)", a.error_margin);
        println!("  serial supply reliability     : {:.4}", a.supply_reliability);
        println!("  effective replacement R0      : {:.4}  (must exceed 1)", a.effective_r0);
        if a.stockpile_generations.is_infinite() {
            println!("  stockpile generations         : unbounded (full closure)");
        } else {
            println!("  stockpile generations         : {:.1}", a.stockpile_generations);
        }
        println!("  weakest gate                  : {:.4}  (>=1 passes all)", a.weakest_gate);
        println!("  population after {generations} gen      : {:.1}{}", a.population_after, if a.extinct { " (extinct)" } else { "" });
        println!("  verdict: {}\n", a.verdict);
    }
}
