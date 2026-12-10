# On-device models for a phone media-downloader app ("JEV-based open model")

Scope note: the current date is 2026-12-09. Every speed number found was **measured on a flagship** (Galaxy S26 Ultra, iPhone 17 Pro, Snapdragon Hexagon v79 phone). None were measured on a mid-range Android phone. Any mid-range figure below is labelled ESTIMATE.

## Q0. User lead (added 2026-12-10): "JEV is a System One model by Typesafe AI". Verified?

### Takeaway
**Confirmed, and this replaces JEPA as the most plausible meaning of "JEV".** Jev is a real model from TypeSafe AI, a San Francisco lab. It launched on 2026-09-15 as the first "System One model": a decision and classification model that returns typed choices and calibrated probabilities, not text. It is **proprietary and cloud-API-only**. There are no open weights, no published parameter count and no architecture paper, so **the official Jev cannot be bundled in a phone app**. The closest bundleable option is a community, unaffiliated, Apache-2.0 "Jev-Style" open-weight imitation built on Qwen3.5-0.8B (0.53 GB at Q4).

### Cited Findings
- **Organization and launch.** TypeSafe AI announced "Introducing System One Models & Jev" on **Sep 15, 2026**, written by founder Diogo Almeida (ex-OpenAI, InstructGPT/ChatGPT). Jev was "available today in early access" after "two years in stealth". It uses a "new model architecture, parallel sampler" and a training method called Reinforcement Learning for Calibrated Decisions (RLCD) — [TypeSafe blog](https://typesafe.ai/blog/introducing-system-one-models-and-jev)
- **License and weights.** Wikipedia's infobox gives the license as **Proprietary** and the stable release as jev-1.13.0. The company was founded in 2024 by Almeida, Erik Gafni and Sasha Sheng, with a $40M seed round led by DCVC. It states: "TypeSafe has not published Jev's architecture, weights, or a technical paper. The company describes it as transformer-based. Outside observers have suggested the model may be built on an open-weight LLM or a BERT-like architecture" — [Wikipedia: Jev (AI model)](https://en.wikipedia.org/wiki/Jev_(AI_model)); funding also reported in [BusinessWire](https://www.businesswire.com/news/home/20260915525333/en/TypeSafe-AI-Emerges-From-Stealth-With-%2440M-in-Funding-With-New-Model-for-Composable-AI) (title only, not opened)
- **Parameter count: not published.** No source found gives one. See the Wikipedia quote above.
- **Current versions.** Docs list `jev-1.14.0` (available from Oct 14, 2026) and `jev-1.13.0`. Input is text and PNG/JPEG images. It "does not natively accept audio or video (yet)" — [TypeSafe docs: Models](https://docs.typesafe.ai/models)
- **What it does.** You send a `state` (string, JSON or string array) plus typed questions: `noul` (yes/no), `choice` (unordered), and `score` (ordered). Jev returns one probability distribution per question, all answered in parallel, with no dependencies between questions. The API input limit is 64K tokens (32K for state plus the longest question). A choice supports up to 255 options. Jev 1.14 adds an experimental image `box` (bounding-box) question — [Wikipedia](https://en.wikipedia.org/wiki/Jev_(AI_model)); [TypeSafe blog](https://typesafe.ai/blog/introducing-system-one-models-and-jev)
- **"System One".** The name refers to Kahneman's fast, intuitive System 1 from *Thinking, Fast and Slow*, as opposed to slow, deliberate System 2 (LLM reasoning) — [TypeSafe docs: System One](https://docs.typesafe.ai/concepts/system-one); [TypeSafe blog FAQ](https://typesafe.ai/blog/introducing-system-one-models-and-jev). "Jev" is named after William Stanley Jevons (Jevons paradox) — same sources.
- **Vendor claims.** End-to-end latency of 70–500 ms. Input costs $0.042 per million tokens and output is "FREE". The service is "currently based" on the US West Coast. Claims of "193.6x faster, 444.6x cheaper" come from the company's own workflow evals, which it says are "on the higher end of real world gains" — [TypeSafe blog](https://typesafe.ai/blog/introducing-system-one-models-and-jev); [typesafe.ai](https://typesafe.ai/). An independent write-up notes that "the benchmarks and cost figures come from the company itself" — [MindStudio](https://www.mindstudio.ai/blog/jev-system-one-model-launch)
- **Access.** Jev is used through the public API (`docs.typesafe.ai/api`) — [Zapier blog, 2026-09-24](https://zapier.com/blog/jev/). There is a LangChain integration (`langchain_typesafe`) — [LangChain blog](https://www.langchain.com/blog/building-a-harness-with-jev). The enterprise page mentions zero data retention and no training on customer inputs. My summary of that page did not show any on-prem, self-hosted or on-device offering — [typesafe.ai/enterprise](https://typesafe.ai/enterprise)
- **Community open-weight look-alikes on Hugging Face** (none are from TypeSafe). A search for "JEV" on HF returns dozens of third-party "Jev-style" decision models. Examples:
  - `chaoliangUNSW/Jev-Style-0.8B-Decision-v3-GGUF`: Apache-2.0, built on Qwen3.5-0.8B. Q4_K_M is **0.53 GB** (Q8_0 0.81 GB, F16 1.52 GB) with a 25,600-token input. The card says it is "Not affiliated with TypeSafe AI". It needs a custom `jev-score` libllama scorer, because plain llama.cpp chat "do[es] not produce decisions". The author reports it scores 68.2% on Banking77 zero-shot and 64.1% on JevBench, and says "Jev (API) has higher accuracy than v3 on each of these sets". The card discloses that "Some training data has restrictive or unclear terms, and some training rows are outputs of OpenAI and Anthropic models". The separate 2B v4 was "trained in part on soft labels distilled from TypeSafe Jev 1.14 through its public API". Latency was measured only on an Apple M1 Max — [HF card](https://huggingface.co/chaoliangUNSW/Jev-Style-0.8B-Decision-v3-GGUF)
  - Others include `openbmb/MiniCPM-OCR-Jev` (Apache-2.0, Qwen3.5-2B base, OCR correctness decisions), `alibiserikbay/JevK5` (Qwen3.5-4B, "jev-alternative") and several 27B "JEV" distills. None of them are on-device-sized except the 0.8B and 2B ones — [HF search "JEV"](https://huggingface.co/models?search=JEV)
- **Search coverage.** Queries used: "Typesafe AI JEV model", "\"Typesafe AI\" \"System One\"", and HF hub searches "JEV" and "typesafe". The first two hits were the official site and docs, so the J-EV/Jev and "System 1" spelling variants were not needed.

### Inferences
- **Interpretation.** The user's "JEV based open model" almost certainly means TypeSafe's **Jev**. The JEPA reading in Q1 is now the less likely one. But "open" doesn't fit: the official Jev is closed. "JEV based open model" therefore most likely means one of the open **Jev-style** community models, or a small open model used in a Jev-like "decision" way.
- **Feasibility of the official Jev on-device: no.** It has no weights, and it is a cloud API with network round-trips (70–500 ms server time is vendor-claimed and excludes mobile network latency). It is also in early access. Calling it from the app is technically easy, since it's a cheap HTTPS API, but that drops the on-device, offline and private properties. It would also send the user's library metadata to a third party.
- **Feasibility of a Jev-style open model on a phone: plausible but unproven (ESTIMATE).** The 0.8B v3 is a standard Qwen3.5-0.8B GGUF at 0.53 GB, a size that runs well within mid-range phone RAM. The bundled `jev-score` is a small libllama C++ program, so an NDK port to Android is realistic. No phone latency has been measured. Single forward-pass scoring (no autoregressive decode) should make each decision much faster than generating a tool call with an LLM of the same size. The licence/provenance caveats above (OpenAI/Anthropic outputs, Jev API distillation for v4) are a risk only if the app is distributed. They matter less for personal use.
- **Fit for this app.** A Jev-style decision model suits these jobs:
  - intent routing ("is this a download / convert / search / organize request?")
  - picking a format from a fixed list (mp3 / m4a / mp4-720 ...)
  - auto-tagging library items into fixed categories (map title, description and subtitles to tags)
  - yes/no checks ("is this a playlist URL?", "is this a duplicate title?")

  It **cannot generate free values**: channel URLs, "last 5", file names and summaries. So it complements a small LLM (Q2) or regex/slot extraction rather than replacing it. Summaries of subtitles still need a generative model.
- **Updated recommendation (inference).** Use a two-tier setup:
  1. a tiny decision model (Jev-style 0.8B Q4, 0.53 GB, or simply constrained-choice scoring with the same Qwen3.5-0.8B) for fast routing and tagging
  2. a 1–2B generative model only where text or arguments must be produced, downloaded on demand

  Tier 1 can also be done with any small LLM by scoring option logits, which is the Jev-style technique, without the community weights.

### Gaps
- Jev's parameter count, architecture, and whether TypeSafe offers on-prem or edge deployment are all **unpublished or unconfirmed**. I found no evidence of an on-device SDK.
- No independent (non-vendor) benchmark of Jev's accuracy was found. JevBench is a community board and its provenance was not checked.
- No measured latency or memory for any Jev-style model on Android or iOS.
- TypeSafe's Terms of Use were not read. Whether distilling from the Jev API (as the community 2B v4 did) is permitted was not checked.

## Q1. JEPA family: what it is, sizes, license, mobile use, what it could do in the app

### Takeaway
V-JEPA 2 / 2.1 are self-supervised **video encoders** that output embeddings, not text. They are MIT-licensed, range from about 80M parameters (V-JEPA 2.1 ViT-B) to 2B, and are good at video classification once a probe head is added. VL-JEPA (Dec 2025, 1.6B) is the only JEPA that maps video to language, and it predicts text *embeddings*, not tokens. No evidence was found of any JEPA model running on a phone. (Updated: "JEV" turned out to be TypeSafe's Jev, see Q0. JEPA is kept here as the fallback reading.) Under the JEPA reading, what the user actually wants (a small, smart model in the app) is served by a small LLM, with a JEPA encoder as an optional add-on.

### Cited Findings
- V-JEPA 2 pretrained checkpoints: ViT-L/16 300M (256px), ViT-g/16 1B (256px), ViT-g/16 1B (384px). V-JEPA 2.1 checkpoints: ViT-L/16 300M, ViT-g/16 1B, ViT-G/16 2B (all 384px). PyTorch Hub also exposes `vjepa2_1_vit_base_384` — [facebookresearch/vjepa2 README](https://github.com/facebookresearch/vjepa2)
- The V-JEPA 2.1 release includes 384px ViT-B/L/g/G checkpoints of "approximately 80M, 300M, 1B and 2B parameters" — [abhik.ai V-JEPA 2 notes](https://www.abhik.ai/papers/vjepa2); also [Medium: V-JEPA 2 in practice](https://medium.com/@aminfadaeinejad.edu/16-v-jepa-2-in-practice-loading-feature-extraction-and-fine-tuning-the-encoder-85aafe60fb0a) (secondary)
- There is no official Hugging Face repo `facebook/vjepa2.1-vitb-384` (404 when queried). A community upload `apiantonio/vjepa2.1-vit-base-384` describes itself as a "Video Classification model with 0.1B parameters" — [HF](https://huggingface.co/apiantonio/vjepa2.1-vit-base-384)
- The official HF V-JEPA 2 ViT-L (`facebook/vjepa2-vitl-fpc64-256`) has license **MIT** and 325,971,328 parameters (F32, so about 1.3 GB at fp32). Its pipeline tag is video-classification / feature-extraction, and it is usable through `transformers` — [HF model page](https://huggingface.co/facebook/vjepa2-vitl-fpc64-256)
- Architecture: ViT-L encoder is 300M (width 1024, 24 layers) and ViT-g is 1B (width 1408, 40 layers). The predictor is a 22M ViT-s used only in pretraining — [arXiv 2506.09985](https://arxiv.org/html/2506.09985v1)
- Frozen-encoder plus 4-layer attentive-probe results: ViT-L 300M gets SSv2 73.7, Diving48 89.0, K400 85.1. ViT-g 1B gets SSv2 75.3, K400 86.6. On motion-heavy SSv2 these beat much larger image encoders such as SigLIP2 1.2B (49.9) and DINOv2 1.1B (50.7) — [arXiv 2506.09985](https://arxiv.org/html/2506.09985v1)
- Scaling from ViT-L to ViT-g adds only about +1.5 points on average, so the 300M model keeps most of the quality — [arXiv 2506.09985](https://arxiv.org/html/2506.09985v1)
- For video QA, V-JEPA 2 is paired with a **7–8B LLM** decoder (for example ViT-g + Llama 3.1 8B). The encoder alone produces no text — [arXiv 2506.09985](https://arxiv.org/html/2506.09985v1)
- VL-JEPA (arXiv 2512.10942, Dec 2025) is a vision-language JEPA that "predicts continuous text embeddings instead of tokens" and supports zero-shot captioning and classification — [arXiv](https://arxiv.org/abs/2512.10942), [HF papers](https://huggingface.co/papers/2512.10942)
- VL-JEPA uses a ViT-L backbone with **1.6B total parameters**. It scores 67.4 on one VQA-style benchmark, against 64.7 for SmolVLM-2B and 44.8 for SmolVLM-500M (rebuttal table). It claims "50% fewer trainable parameters" than comparable generative VLMs — [OpenReview](https://openreview.net/forum?id=tjimrqc2BU); [arXiv v1](https://arxiv.org/html/2512.10942v1)

### Inferences
- **Superseded 2026-12-10, see Q0:** "JEV" is confirmed to be TypeSafe AI's Jev, so the JEPA reading below is now the fallback interpretation.
- **Which reading of "JEV" is more plausible (original analysis).** "JEV" is closest in spelling to **JEPA**, and a video model suits a video app. That supports the JEPA reading as the literal interpretation. But the user's goal of a "REALLY good and small" model *inside the app* is something JEPA cannot deliver alone. V-JEPA 2 cannot chat, follow commands or summarize. It only produces embeddings. The useful answer covers both: a small LLM is the core, and a JEPA encoder is optional. If the user meant "a generally good small open model", the LLM section below is the answer.
- **Features a JEPA encoder could realistically support.** All of these use clip embeddings computed once per downloaded video, ideally in the background while charging:
  - embedding-based near-duplicate detection and dedupe (cosine similarity, no head needed)
  - "more like this" similarity search across the library (no head)
  - scene and shot-change detection (distance between consecutive clip embeddings, no head)
  - auto-tagging or activity classification (needs a trained attentive probe or linear head)
  - text-to-video search (needs VL-JEPA or a CLIP-style text tower, because V-JEPA 2 has no text side)
- **What it needs on top.** For classification it needs a probe head. Meta ships SSv2, Diving48 and EK100 probes, but these are research label sets, not consumer tags. For any text output it needs a text decoder (an LLM) or VL-JEPA.
- **Size reality (ESTIMATE).** ViT-B at about 80M is about 80 MB at int8 and about 160 MB at fp16. ViT-L at 300M is about 300 MB at int8. Video encoders process many frames × patches per clip (for example 16+ frames at 256–384px), so on-phone latency per clip is likely seconds on CPU/GPU. That suits background batch indexing, not real-time use.
- **A lighter alternative for this app.** For dedupe and search, a small image encoder on a few sampled frames, plus perceptual hashing, may beat a video JEPA on cost. JEPA's advantage is motion understanding (SSv2), which matters little for "is this the same video?".

### Gaps
- **No evidence was found of V-JEPA 2/2.1 or VL-JEPA running on a phone.** I found no ExecuTorch, LiteRT or ONNX Mobile exports and no measured latency. This is the central caveat for the JEPA interpretation.
- Exact parameter count and license of the official V-JEPA 2.1 ViT-B checkpoint were not confirmed. The official HF repo was not found, and the license is assumed to be the same MIT as the repo but this is unverified.
- Whether VL-JEPA weights are publicly released, and under what license, was not checked.
- No JEPA release newer than V-JEPA 2.1 / VL-JEPA (for example a "V-JEPA 3" in 2026) was found. The search was limited, so absence is not confirmed.

## Q2. Small generative / multimodal LLMs for phones (2025–2026)

### Takeaway
The task's candidate list is dated. **Gemma 4 (E2B/E4B, released about March 2026) supersedes Gemma 3n**, Qwen3.5 (Feb 2026) supersedes Qwen3, and Liquid's **LFM3 (2026-10-27)** supersedes LFM2/2.5. The best measured small-model combination of speed, memory and tool use is LFM3-1.7B (vendor-reported, custom license). The cleanest permissive-license options are Qwen3.5-0.8B (Apache-2.0) and Gemma 4 E2B (tagged Apache-2.0, with a link to the Gemma 4 terms). Gemma 4 E2B is also exposed through AICore as Gemini Nano on supported phones, which means no download.

### Cited Findings

**Comparison table** (all speeds measured on flagships, not mid-range)

| Model | Params | On-disk / quant | Peak memory | Decode tok/s (device) | License | Tool use | Source |
|---|---|---|---|---|---|---|---|
| Gemma 4 E2B-it (LiteRT-LM) | 5.12B total (BF16 safetensors), "effective 2B" | **2,583 MB** `.litertlm`, mixed 2/4/8-bit; text weights ~0.8 GB in RAM, 1.12 GB embeddings memory-mapped | 1,733 MB CPU / 676 MB GPU (S26 Ultra) | 46.9 CPU / 52.1 GPU (S26 Ultra); 25.0 CPU / 56.5 GPU (iPhone 17 Pro); up to 91.7 GPU with speculative decoding (summarize task) | `apache-2.0` tag, but license_link points to the Gemma 4 license page (conflict, unresolved) | LiteRT-LM has built-in function calling | [LiteRT card](https://huggingface.co/litert-community/gemma-4-E2B-it-litert-lm), [HF main](https://huggingface.co/google/gemma-4-E2B-it) |
| Gemma 4 E4B | "8B" total per LFM3 table | n/a | 6.15 GB (iPhone 17 Pro, llama.cpp Q4_0, 32K ctx) | 15.4 (iPhone 17 Pro) | as E2B | BFCL V4 48.25 | [Liquid LFM3 blog](https://www.liquid.ai/blog/lfm3) |
| LFM3-1.7B (Oct 2026) | 1.73B | llama.cpp Q4_0 (file size n/a) | 1.90 GB (iPhone 17 Pro, 32K ctx) | 43.6 (iPhone 17 Pro); prefill 1,061 | `other` / **lfm1.0** (custom, terms not read) | BFCL V4 71.39, ToolSandbox 80.36, IFEval 96.66 (vendor) | [Liquid LFM3 blog](https://www.liquid.ai/blog/lfm3), [HF](https://huggingface.co/LiquidAI/LFM3-1.7B) |
| Qwen3.5-0.8B (Feb 2026) | 873M, image-text-to-text | n/a | n/a | n/a | **Apache-2.0** | n/a | [HF](https://huggingface.co/Qwen/Qwen3.5-0.8B) |
| Qwen3.5-4B | 4.7B | Q4_0 | 4.53 GB (iPhone 17 Pro) | 15.5 (iPhone 17 Pro) | Apache-2.0 (family) | BFCL V4 55.12 | [Liquid LFM3 blog](https://www.liquid.ai/blog/lfm3) |
| MiniCPM5-2B | 2.5B | Q4_0 | 3.15 GB (iPhone 17 Pro) | 15.8 (iPhone 17 Pro) | n/a | BFCL V4 62.65 | [Liquid LFM3 blog](https://www.liquid.ai/blog/lfm3) |
| Gemma 3 1B-IT (2025, older) | 1B | 1,005 MB `.task` q8 | 1,504 MB CPU RSS | 29 CPU / 24 GPU (Android, AI Edge Gallery) | Gemma (gated) | n/a | [litert-community/Gemma3-1B-IT](https://huggingface.co/litert-community/Gemma3-1B-IT/blob/main/README.md) |
| Gemma 3 270M-it (2025) | 268M | n/a | n/a | n/a | **Gemma license, gated** | intended for fine-tuning to narrow tasks | [HF](https://huggingface.co/google/gemma-3-270m-it) |
| Llama 3.2 1B Instruct Q4_0 (llama.cpp) | 1B | 773 MB GGUF | ~439 MiB host + 504 MiB NPU repack | **51.6** decode, 136 prefill (Snapdragon Hexagon v79 NPU, flagship) | n/a, see Gaps | n/a | [Liquid4All llama.cpp Snapdragon bench](https://github.com/Liquid4All/benchmarks-llama.cpp/blob/benchmarks/docs/backend/snapdragon/README.md) |

- Gemma 4 E2B card states: "On supported Android devices, Gemma 4 is available through Android AI Core as Gemini Nano, which is the recommended path for production applications." Vision and audio sub-models load on demand to save memory. Max context is 32K — [LiteRT card](https://huggingface.co/litert-community/gemma-4-E2B-it-litert-lm)
- LFM3 is a family of six 2B-class models (text 1.7B, VL-2B, Audio-2B, Omni-2B, and two "decision" models). It was post-trained for agentic harnesses and tool calling and has a 256K context. On iPhone 17 Pro it decodes "1.8 to 2.8 times faster than the next one" and uses the least memory. The KV cache for 128K context is 1.6 GB, against 4.3 GB for Qwen3.5-4B. Benchmarks were run on Galaxy S26 Ultra and OnePlus 15 among others, but the published phone chart is iPhone 17 Pro only — [Liquid LFM3 blog, 2026-10-27](https://www.liquid.ai/blog/lfm3)
- LFM3-1.7B scores lower on knowledge (GPQA 63.4, against 75.8 for Qwen3.5-4B) and scores 0.50 on AA-Omniscience with 92.9% non-hallucination (vendor) — [Liquid LFM3 blog](https://www.liquid.ai/blog/lfm3)
- LFM2.5-1.2B "fits under 1GB" (secondary snippet). LFM2.5-2.6B ran at 17 tok/s on a OnePlus 13 CPU (secondary snippet) — [search snippets via Google redirect, low confidence](https://www.liquid.ai/blog/lfm3)
- A pure 4-bit LFM3 checkpoint is 0.89 GB and decodes at 84 tok/s on a Snapdragon phone with a vendor SDK (TheStage) — [TheStage blog](https://app.thestage.ai/blog/Android-SDK:-the-fastest-LLM-runtime-for-Snapdragon?id=24) (vendor, phone model not captured)
- Gemma 3n E2B/E4B (June 2025) is now an older generation. Gemma 3n demo generation was reported at "4-5 tokens per second" in one HN comment (anecdotal, dated) — [HN](https://news.ycombinator.com/item?id=44389202)

### Inferences
- **Sweet spot (conditional, inference).** The deciding constraints for a mid-range 6–8 GB Android phone are listed here, with which candidates pass:
  1. *Peak RAM ≤ ~2 GB* (leaves room for the app, ffmpeg and the OS). Passes: LFM3-1.7B (1.9 GB at 32K ctx, less at short ctx), Gemma 4 E2B GPU path (676–791 MB), Llama 3.2 1B, Qwen3.5-0.8B (likely, unmeasured). Fails: Gemma 4 E4B, Qwen3.5-4B, MiniCPM5-2B.
  2. *Reliable tool calling* for "download last 5 videos as mp3" → JSON. Best measured: LFM3-1.7B (BFCL 71.4, vendor). Gemma 4 E2B has runtime function-calling support but no BFCL number was found. The sub-1B models are likely weak at free-form tool calls but usable with constrained or grammar decoding and a small fixed tool schema.
  3. *Permissive license*. Qwen3.5 (Apache-2.0), Gemma 4 (Apache-2.0 tag, verify the linked terms) and V-JEPA 2 (MIT) pass. LFM3 has the custom lfm1.0 license, which needs reading. Gemma 3 uses the gated Gemma license.
  4. *Download size ≤ ~1 GB*. LFM3 Q4 (~0.9 GB), Llama 3.2 1B Q4 (773 MB) and Qwen3.5-0.8B Q4 (ESTIMATE ~0.5–0.6 GB) pass. Gemma 4 E2B (2.58 GB) fails unless it is provided by AICore.
  - Net: the **1–2B class at 4-bit** is the sweet spot. LFM3-1.7B is the strongest if its license is acceptable. Qwen3.5-0.8B or 2B is the Apache fallback. On AICore-capable phones, call Gemini Nano / Gemma 4 instead of shipping anything.
- **Mid-range speed (ESTIMATE).** Decode is memory-bandwidth-bound. Mid-range SoCs (Snapdragon 7-series, Dimensity 7000/8000) have roughly 40–60% of flagship LPDDR5X bandwidth, so expect roughly **10–25 tok/s** for a 1–2B Q4 model on CPU. That is fine for short JSON tool calls (<100 tokens, so 2–8 s) and slow but acceptable for subtitle summaries.
- Since the "model" is mainly a command parser, a 270M–0.8B model fine-tuned on the app's own tool schema is a viable smaller option. Gemma 3 270M is positioned for exactly this kind of narrow fine-tuning, but it carries the Gemma license.

### Gaps
- **No measured tokens/sec on any mid-range Android phone** was found for any 2026 model. All numbers are from S26 Ultra, iPhone 17 Pro or a flagship Snapdragon NPU.
- Not researched or sourced this session: SmolLM3, SmolVLM, Phi-4-mini, Qwen3-VL small, Llama 3.2 license terms (Llama Community License, from memory only), Qwen3.5-2B specs, and Gemma 4 E2B BFCL score.
- LFM3 `lfm1.0` license terms were not read (from memory, earlier LFM licenses allowed free commercial use below a revenue threshold, so verify before relying on this).
- Gemma 4 license conflict: the HF tag says apache-2.0, while the license_link goes to ai.google.dev/gemma/docs/gemma_4_license. Not resolved.
- Q4 GGUF file sizes for Qwen3.5-0.8B and LFM3-1.7B were not directly measured.

## Q3. On-device runtimes, APK size, and first-use model download

### Takeaway
Use **LiteRT-LM** (Google, powers AI Edge Gallery, `.litertlm` format, built-in function calling, Android/iOS/desktop/web) or **llama.cpp** (GGUF, widest model coverage, Hexagon NPU backend). Ship the model **outside the base APK**, either via Play for On-device AI "AI packs" (beta, install-time / fast-follow / on-demand) or a self-hosted first-run download. On AICore-capable phones, ML Kit GenAI Prompt API gives Gemini Nano with no model download.

### Cited Findings
- LiteRT-LM is "a specialized orchestration layer built directly on top of LiteRT". It provides XNNPack CPU and ML Drift GPU acceleration plus "KV-cache management, prompt templating, and function calling". It is "the same technology powering the Google AI Edge Gallery". It targets Android, iOS, desktop, IoT, and web via LiteRT-LM.js — [litert-community Gemma 4 E2B card](https://huggingface.co/litert-community/gemma-4-E2B-it-litert-lm)
- Speculative decoding in LiteRT-LM raises Gemma 4 E2B GPU decode on S26 Ultra from 51.5 to 66.5–91.7 tok/s depending on task — [same card](https://huggingface.co/litert-community/gemma-4-E2B-it-litert-lm)
- A community example loads `gemma-4-E2B-it.litertlm` into an Android app with LiteRT-LM — [HF discussion #53](https://huggingface.co/litert-community/gemma-4-E2B-it-litert-lm/discussions/53); a minimal Kotlin app is described with a "2.5GB model" — [Medium](https://medium.com/@gabi.preda/running-gemma-4-e2b-on-android-a-minimal-kotlin-app-4272609bedc9)
- llama.cpp has an experimental Hexagon NPU backend (`ggml-hex`, HTP v79/v81). Llama-3.2-1B Q4_0 (773 MB) decoded at 51.6 tok/s with 617 ms load time on a flagship Snapdragon — [Liquid4All benchmarks-llama.cpp](https://github.com/Liquid4All/benchmarks-llama.cpp/blob/benchmarks/docs/backend/snapdragon/README.md)
- Qualcomm (Apr 2026) documents llama.cpp + KleidiAI acceleration on mobile CPUs with Qualcomm Matrix Extensions — [Qualcomm dev blog](https://www.qualcomm.com/developer/blog/2026/04/llama-models-acceleration-on-cpu-qmx)
- On NPU, TTFT improved about 4× but decode only about 1.7×, because decode is memory-bandwidth-bound — [dev.to](https://dev.to/jdshah/why-my-llm-runs-4x-faster-on-hardware-i-had-never-heard-of-9b9)
- **Play for On-device AI (beta)** packages models as "AI packs" in the app bundle (`com.android.ai-pack` Gradle plugin) with delivery types `install-time | fast-follow | on-demand`. It supports device targeting so different models go to different devices, and `AiPackState` reports size and download state — [Android Developers](https://developer.android.com/google/play/on-device-ai)
- "Each AI pack can be up to 1.5GB compressed" — [hireflutterdev (secondary, not confirmed on the official page)](https://hireflutterdev.co/blog/on-device-ai-app-size-cost); still "in beta as of August 2026" — [ranjankumar.in (secondary)](https://ranjankumar.in/on-device-ai-privacy-attack-surface)
- An open LiteRT-LM issue requests docs for delivering `.litertlm` models with Play AI packs — [GitHub #4177](https://github.com/google-ai-edge/LiteRT-LM/issues/4177)
- **ML Kit GenAI Prompt API** gives third-party apps direct access to Gemini Nano on supported devices (originally flagships such as Pixel 8 Pro and Galaxy S25 Ultra; API 34+; no emulator). The device list now includes, for example, Xiaomi 15T Pro and 17T Pro — [ML Kit GenAI overview](https://developers.google.com/ml-kit/genai?hl=bn), [ML Kit Prompt API](https://developers.google.com/ml-kit/genai/prompt/android?hl=ja), [LinkedIn summary (secondary)](https://www.linkedin.com/posts/breera-hanif-1631b7135_android-genai-mlkit-activity-7376290752810790912-gkJA)
- A Flutter plugin `google_mlkit_genai_prompt` exists — [pub.dev](https://pub.dev/packages/google_mlkit_genai_prompt/versions)

### Inferences
- **Recommended layering:**
  1. If the device supports AICore / Gemini Nano, use the ML Kit Prompt API (0 MB added).
  2. Otherwise, download a 1–2B Q4 model on first use of the AI feature, via an on-demand AI pack on Play or a self-hosted HTTPS download for sideloaded or F-Droid builds.
  3. Keep the base APK model-free.
  - For a yt-dlp-style app likely distributed **outside Play**, AI packs won't apply, so a self-hosted download with checksum verification is the practical path.
- **APK overhead (ESTIMATE, unsourced).** The native runtime library adds roughly single-digit to low-tens of MB per ABI for llama.cpp or LiteRT-LM. Limit to arm64-v8a.
- iOS: LiteRT-LM and llama.cpp both run on iOS (Gemma 4 E2B iPhone 17 Pro numbers above). Apple's Foundation Models framework is a zero-download option there (see Gaps).

### Gaps
- Not sourced this session:
  - Apple Foundation Models framework (iOS 26): its on-device model size, device support and tool-calling API
  - MLC LLM, ExecuTorch and ONNX Runtime Mobile status and APK overhead
  - exact native-library sizes for LiteRT-LM and llama.cpp
- The official AI-pack size limit was not confirmed from Google's page. The 1.5 GB figure is secondary.
- Which Gemini Nano version / Gemma 4 variant AICore serves on which devices, and whether mid-range phones are covered, was not verified.

## Q4. Useful in-app tasks and speech-to-text

### Takeaway
The highest-value tasks are (1) natural-language → yt-dlp tool calls, (2) summarizing subtitles or transcripts, and (3) tagging and organizing the library. Each needs only a 1–2B text model. Speech-to-text for videos without subtitles fits in a separate tiny ASR model. Moonshine streaming-tiny is 44M parameters and MIT-licensed (English only).

### Cited Findings
- Moonshine streaming-tiny: 44,054,720 parameters (F32, about 176 MB unquantized), **MIT** license, English only, ASR pipeline in `transformers`, released Jan 2026 — [HF moonshine-ai/moonshine-streaming-tiny](https://huggingface.co/moonshine-ai/moonshine-streaming-tiny)
- LFM3 includes an Audio-2B variant (speech in), and Gemma 4 E2B accepts text, image and audio inputs with on-demand audio sub-model loading. Either could in principle transcribe without a separate ASR model — [Liquid LFM3 blog](https://www.liquid.ai/blog/lfm3); [Gemma 4 E2B LiteRT card](https://huggingface.co/litert-community/gemma-4-E2B-it-litert-lm)
- LFM3-1.7B is tuned for tool calling and agent harnesses (BFCL V4 71.39, IFStruct 93.72, vendor), which matches the "command → tool call" task — [Liquid LFM3 blog](https://www.liquid.ai/blog/lfm3)
- Gemma 4 E2B with speculative decoding reaches 47.5 tok/s on CPU and 91.7 tok/s on GPU for "Summarize text" on S26 Ultra — [LiteRT card](https://huggingface.co/litert-community/gemma-4-E2B-it-litert-lm)

### Inferences
- **NL → tool call** ("download the last 5 videos from this channel as mp3"). Map the request to a fixed JSON schema, for example `{action: download, source: channel_url, limit: 5, format: mp3}`, and let deterministic code build the yt-dlp arguments. Use constrained or grammar decoding (llama.cpp GBNF / JSON schema, or LiteRT-LM function calling) so even a 0.8–1.7B model produces valid calls. The model never generates raw shell flags (safety).
- **Subtitle/transcript summary.** Prefill dominates. Use the existing `.vtt/.srt` from yt-dlp when available and chunk long transcripts. At mid-range speeds (ESTIMATE 10–25 tok/s decode, a few hundred tok/s prefill on CPU), a 10-minute transcript (~1.5–2K tokens) is roughly 10–30 s.
- **Tagging/organizing.** Short LLM classification over title, description and subtitles is cheaper and more useful than video-pixel analysis. A JEPA or image encoder helps only for dedupe and similarity.
- **ASR.** Run it only when no subtitles exist, as a background job. Moonshine tiny (44M) or whisper.cpp tiny/base would do. Multilingual needs point to Whisper, because Moonshine tiny is English-only.
- **Suggested bundle for this app (inference):**
  - base APK: no model
  - on demand: one 1–2B Q4 LLM (~0.9 GB), plus Moonshine tiny (~50 MB int8, ESTIMATE)
  - optional "smart library" pack: small video/image encoder (V-JEPA 2.1 ViT-B ~80M, about 80 MB int8, ESTIMATE)

### Gaps
- whisper.cpp tiny/base file sizes and Android real-time factors were not sourced this session (from memory: tiny ≈ 75 MB, base ≈ 142 MB ggml fp16; verify).
- No measured Moonshine latency on Android was found.
- No published accuracy for any sub-2B model on a yt-dlp-style command-to-JSON task exists. It would need an in-house eval.
