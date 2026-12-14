mod engram_budget;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let quant = args.windows(2).find(|w| w[0] == "--quant").map(|w| w[1].as_str()).unwrap_or("UD-Q4_K_M");
    let spec = engram_budget::plan_gguf_footprint(quant, 262_144);
    println!(
        "Qwen4-35B-A3B-Uncensored ({}) | build={} | weights={:.1} GB | engram_mmap={:.1} GB | vram={:.1} GB",
        quant, spec.quant, spec.shards_gb, spec.engram_table_gb, spec.total_vram_gb
    );
}
