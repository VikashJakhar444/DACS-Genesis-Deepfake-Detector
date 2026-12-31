# PSYCHOLOGY MODULE 02: COGNITIVE ENTROPY (STRUCTURAL LOGIC)

**Version:** 1.1.0 (Codex Compliant)
**Dependencies:** None (Pure Rust standard library zero-dependency lexer)

## 1. Philosophy: The Forgery of Logic
Writing source code, configuration files, or logical scripts is a high-bandwidth cognitive task. It taxes human working memory. Because of this, human logic structures tend to be asymmetrical, dense, and "messy." Large Language Models (LLMs) do not experience cognitive load. They generate code probabilistically, resulting in hyper-verbose, symmetrical, and "smooth" abstract syntax trees. We can detect synthetic logic by measuring the absence of mental struggle.

## 2. Halstead Difficulty (The Mental Effort Test)
* **The Cognitive Law:** Introduced by Maurice Halstead in 1977, Halstead Complexity Measures track the ratio of unique operators to unique operands. Human code naturally increases in $Difficulty$ as $Volume$ increases because the human mind must build complex abstractions to manage state.
* **The Deepfake Detection:** `verify_halstead_difficulty()` scans the source code to compute the structural density ($Difficulty / Volume$). LLMs often generate massive amounts of low-density boilerplate (e.g., repeating simple linear `if/else` patterns 50 times rather than writing a complex nested map). If the density falls below the biological human baseline, the logic is computationally generated.

## 3. Comment-to-Code Redundancy (The Helpfulness Trap)
* **The Cognitive Law:** Humans use code comments to explain *Why* (context, hacks, business logic) because the code already explains *What*. The lexical sets of human comments and human code are structurally distinct.
* **The Deepfake Detection:** Because LLMs are tuned via RLHF to be explicitly "helpful and descriptive," they systematically narrate their own Abstract Syntax Trees. They will write `// Calculate the total sum` directly above `let total_sum = calculate();`. `verify_comment_redundancy()` calculates the Jaccard similarity between comment words and code operands. High redundancy is an unforgeable signature of a synthetic narrator.

## 4. Omega Audit Mitigations
* **The Protobuf / Macro Boilerplate Exploit:** Previous metrics punished low-density code, falsely flagging human-authored compiler outputs (gRPC, Rust Macros). DACS mitigates this via **Structural Periodicity Variance**. Deterministic code generators output mathematically exact repeating structures (Variance = 0). LLMs output probabilistic approximations of boilerplate, introducing stochastic micro-variations (Variance > 0). If low-density code is mathematically exact, it is cleared as a legitimate mechanical tool.