# patterned

This project records its conventions as patterned items. Such items make the code uniform in tools, style, filesystem layout and types, and uniform code is cheaper to review, in each project that applies the items. The design of an item also gives priority to the strengths of its ecosystem. For example, a Rust item prefers a check by the compiler to a check at run time.

Human attention is strictly required for a careful design of items. The agent then applies such items, and an application of an item needs subsequently less review - or rather just the review of the parts of the application that hold actually relevant business logic.

## Skill

Before you plan or implement changes, start the skill `patterned`. This skill contains the library of existing items as well as instructions on how to create new items, modify items (resulting in new versions and changelog texts) or handle updates to items.

## Review markers

Items that are applied have areas that need human review such as the actual business logic.

1. Put a REVIEW marker at the start of each place that needs human judgment: a decision that no item covers, or a part that an item leaves to judgment, for example each part that the `## Review` of a selected pattern or layer lists. Code that only applies an item gets no marker.
2. A REVIEW marker is a comment `REVIEW <n>: <one-sentence summary>` in the comment syntax of the file: e.g. `// REVIEW 3: …` in Rust, `# REVIEW 3: …` in TOML, `<!-- REVIEW 3: … -->` in Markdown. `<n>` is 1 plus the highest marker number in the working tree.
3. After the reviewer approves a marker, delete it. A commit must be free of REVIEW markers.
