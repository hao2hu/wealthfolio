---
name: interview-plan
description: Flesh out an existing implementation plan or specification through a focused user interview, then revise the source Markdown file. Use when the user asks to be interviewed about a plan, design, requirements, UX, or unresolved tradeoffs.
---

# Interview a Plan

Read the supplied plan or specification completely before asking questions.
Treat existing decisions as context, not as unquestionable constraints.

## Interview approach

- Ask a small, coherent group of high-value questions per turn.
- Prefer non-obvious questions whose answers materially affect behavior,
  architecture, UX, migration, privacy, failure handling, or acceptance
  criteria.
- Explain the tradeoff behind a question when the choices would otherwise be
  unclear.
- Do not repeat facts already settled by the document or conversation.
- Maintain a compact list of resolved decisions and genuine open questions.
- Continue until important ambiguity is resolved or the user asks to stop.

Useful areas include user workflows, data ownership, domain invariants,
compatibility, lifecycle states, edge cases, recovery, observability, rollout,
and what evidence will satisfy each acceptance criterion. Only cover areas that
actually apply.

## Deliverable

When the interview is complete:

1. Revise the supplied Markdown file using the decisions reached.
2. Preserve still-relevant content and clearly mark unresolved decisions.
3. Make acceptance criteria observable and testable without prescribing
   unnecessary implementation detail.
4. Summarize the material decisions and identify the updated file.

If no file was supplied, return a revised specification in the conversation and
ask for a destination only if the user wants it saved.
