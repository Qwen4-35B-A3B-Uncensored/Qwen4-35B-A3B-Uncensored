pub struct UncensoredBuildSpec {
    pub quant: &'static str,
    pub shards_gb: f32,
    pub engram_table_gb: f32,
    pub total_vram_gb: f32,
}

pub fn plan_gguf_footprint(quant: &str, ctx_tokens: u32) -> UncensoredBuildSpec {
    let shards_gb = match quant {
        "IQ3_XXS" => 15.8,
        "UD-Q4_K_M" | "Q4_K_M" => 21.4,
        "UD-Q6_K_XL" | "Q6_K" => 29.1,
        "UD-Q8_K_XL" | "Q8_0" => 36.8,
        _ => 22.0,
    };
    let engram_table_gb = 6.2;
    let kv_gb = (ctx_tokens as f32 / 131_072.0) * 3.8;
    UncensoredBuildSpec {
        quant: "abliterated-moe",
        shards_gb,
        engram_table_gb,
        total_vram_gb: shards_gb + kv_gb,
    }
}
