---
name: debug
description: Use when a test fails unexpectedly, something behaves wrong, or a fix didn't work. Before changing any code to make the problem go away.
---
# Debug: root cause first

Adapted from superpowers' `systematic-debugging` (MIT, github.com/obra/superpowers).
No fix without a root cause. A fix that makes the symptom go away without knowing why is a guess.

1. **Reproduce.** Make it happen on demand, ideally as a failing test (it stays as the regression
   test). Read the whole error and stack trace, not just the first line.
2. **Look at what changed.** `git diff`, `git log -5`, recent dependency changes. Compare with a
   working case: the same code path with other input, or a native example (decision 0012's lesson:
   compare with a known-good reference on the same machine before changing anything).
3. **One hypothesis.** "X happens because Y." Write it down, then test it with the smallest
   experiment (a print, a narrower test, one changed input). One variable at a time.
4. **Fix the cause**, not the symptom. The reproducing test now passes; run the whole suite.
5. Record the cause in the feature's `notes.md` if a future session could hit it again.

**Stop signs.** If you catch yourself thinking one of these, go back to step 1:
- "Quick fix for now, investigate later."
- "Just try changing X and see."
- "One more fix attempt." After **3 failed fixes**, stop: the problem is likely the design or a
  wrong assumption. Tell the user what you tried and what you now suspect.
- "It works on my input" without knowing why it failed before.
