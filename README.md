# Qwen4-35B-A3B-Uncensored

Local desktop companion and **Rust** storage/VRAM planner for **Qwen4-35B-A3B-Uncensored**—orthogonal Heretic/abliterated **Qwen4-35B-A3B** sparse Mixture-of-Experts checkpoints (`35B` total MoE + `20B` n-gram/engram embedding tables, `~3B` active parameters per token, `1M` Gated DeltaNet context).

<p align="center">
<img width="200" height="200" alt="images1" src="https://github.com/user-attachments/assets/fefaa2c7-7bab-4968-9483-841babac2a87" /><img width="200" height="200" alt="images2" src="https://github.com/user-attachments/assets/94062932-ef74-404e-b50d-97d909cc0b91" />
<img width="1428" height="796" alt="images3" src="https://github.com/user-attachments/assets/3a279f78-7ff1-4e37-ad51-2ec44089f094" />
<img width="437" height="296" alt="images4" src="https://github.com/user-attachments/assets/4f958af3-f1ae-4b00-8e38-c07c0a709556" />



## Abliterated MoE & Engram Planner (Rust)

- **Heretic & Imatrix Co-Location (`src/engram_budget.rs`)** — accounts for split multi-part GGUF shards (`-00001-of-00002.gguf`) plus companion n-gram/engram tables required by `llama.cpp` and Ollama desktop runners.
- **UD & GSQ-RCO Preset (`configs/qwen4_uncensored.toml`)** — validates runtime flags across `UD-Q4_K_M`, `UD-Q6_K_XL`, and `UD-Q8_K_XL` checkpoints while preserving MTP/vision projections untouched by ablation.
<img width="804" height="577" alt="images5" src="https://github.com/user-attachments/assets/fd0f4190-7ff6-40a7-98a9-0c7c6ec08d5f" />

```bash
cargo run --manifest-path Cargo.toml -- --quant UD-Q4_K_M --ctx 262144
```

<p align="center">
<img width="792" height="555" alt="images6" src="https://github.com/user-attachments/assets/efb0c475-7c11-47d8-8da8-dd6b8c3a35fe" />


## Uncensored GGUF & Companion Table Matrix

| Variant Build | Active Method | Suggested Quant | VRAM / Unified Target |
| --- | --- | --- | --- |
| `Heretic-v3` | Magnitude-preserving OT-Ridge ablation | `UD-Q4_K_M` / `UD-Q8_K_XL` | `32 GB – 48 GB` |
| `UNCENSORED-imatrix` | Post-edit imatrix calibration | `Q4_K_M` / `Q6_K` | `32 GB – 40 GB` |
| `abliterated-UD` | Tensor-aligned orthogonal ablation | `IQ3_XXS` – `Q8_0` | `24 GB – 48 GB` |

<p align="center">
<img width="1852" height="867" alt="images7" src="https://github.com/user-attachments/assets/9ff76ac3-213f-4d60-9fec-ee1a1edd6033" />

