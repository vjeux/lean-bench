import Lib.PadicComparison.Crystalline.CrystallineClasses

/-!
# Kernel type checking of large proof terms

Re-checks with the kernel the theorems of `Lib/PadicComparison/Crystalline/CrystallineClasses.lean`
from the compact Lean proof of the Riemann Hypothesis (https://github.com/lsernau/grh-lean,
`grh-compact`; Copyright 2026 Anthropic, PBC, Apache License 2.0; see NOTICE). That file is
built beforehand as part of the vendored library; this file only hands each proof term, under a
fresh name, to the kernel (`Lean.Kernel.Environment.addDecl`), so nothing but kernel type
checking is timed. One of these proofs takes the kernel about 20 seconds.
-/

-- The heartbeat limit grh-compact's lakefile.toml sets; the kernel check needs more than the
-- default.
set_option maxHeartbeats 4000000

open Lean Elab Command

/-- Type checks copies of the given theorems with the kernel. -/
elab "#kernel_recheck " ids:ident+ : command => do
  for id in ids do
    let name ← liftCoreM <| realizeGlobalConstNoOverloadWithInfo id
    let some (.thmInfo info) := (← getEnv).find? name
      | throwError "{name} is not a theorem"
    let decl := Declaration.thmDecl { info with name := name ++ `kernel_recheck }
    match Kernel.Environment.addDecl (← getEnv).toKernelEnv (← getOptions) decl with
    | .ok _ => pure ()
    | .error e => liftCoreM <| throwKernelException e

#kernel_recheck
  Comparison.IsBijective.isBijectiveOn_of_rootSystems
  hasCrysComparison_chart
  FP.pdReduction_reprBy
  span_range_crysComparison_pull_eq_top
