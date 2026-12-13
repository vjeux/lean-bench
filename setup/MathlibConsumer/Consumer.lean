module

import Mathlib

/-! A project that depends on Mathlib, as cloned by a new user: `setup/cold-cache-restore` times
fetching Mathlib's build from a cache and this module's first build. -/

theorem consumer_example (a b : ℕ) (h : a ≤ b) : a + 1 ≤ b + 1 := by omega
