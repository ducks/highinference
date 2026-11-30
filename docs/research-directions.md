# Research directions (not implemented)

The directory could become a home for reproducible studies of model ancestry and
trait retention. Treat weights as inherited material and measured behavior as
traits, not individual weights as single-purpose genes. Compare known relatives
under fixed prompts, seeds, sampling, tokenizer, backend and quantization settings.
Distinguish known provenance, inferred ancestry and behavioral similarity.

Existing work means we should not claim to invent model genetics:

- Git Re-Basin, https://arxiv.org/abs/2209.04836 — permutation symmetries complicate
  naive weight comparisons; functionally equivalent weights can be arranged differently.
- LLM DNA, https://arxiv.org/abs/2509.24496 — research on functional representations
  for model relationships. Its results are research claims, not a method implemented here.

Possible next experiment: a documented parent, fine-tune and quantized variant
with a small repeatable evaluation suite. Store results, conditions and uncertainty;
ask which changes preserve or degrade specific capabilities. Avoid interpreting
similar outputs alone as proof of a shared weight ancestor.
