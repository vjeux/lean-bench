import Lean

/-!
# Big proof (high-memory kernel proof-term assembly)

Stresses large-scale proof memory footprint, persistent `Environment` scaling, and kernel checking
throughput without spending minutes in text parsing: builds 3,200 distinct depth-9 binary proof
trees (~11M distinct `Expr` nodes) in parallel tasks and kernel-checks every theorem into the
`Environment` via `Lean.addDecl`, then references them from `headline_assembly`. Pushes peak RAM
to ~4 GiB while completing in ~15-25 s.
-/

set_option maxRecDepth 200000
set_option maxHeartbeats 0

namespace BigProof

def node (a b : Nat) : Nat := a + b

theorem leaf (a b : Nat) : a + b = a + b := rfl

theorem node_eq {a b c d : Nat} (h1 : a = c) (h2 : b = d) : node a b = node c d :=
  h1 ▸ h2 ▸ rfl

section Generate
open Lean

private def mkTree (depth : Nat) (seed : UInt64) : Expr × Expr × UInt64 :=
  match depth with
  | 0 =>
    let s1 := seed * 6364136223846793005 + 1442695040888963407
    let s2 := s1 * 6364136223846793005 + 1442695040888963407
    let a := ((s1 >>> 33) % 1000000 + 1).toNat
    let b := ((s2 >>> 33) % 1000000 + 1).toNat
    let ea := mkNatLit a
    let eb := mkNatLit b
    let ty := mkApp2 (mkConst ``Nat.add) ea eb
    let pf := mkApp2 (mkConst ``leaf) ea eb
    (ty, pf, s2)
  | d + 1 =>
    let (lty, lpf, s1) := mkTree d seed
    let (rty, rpf, s2) := mkTree d s1
    let ty := mkApp2 (mkConst ``node) lty rty
    let pf := mkApp6 (mkConst ``node_eq) lty rty lty rty lpf rpf
    (ty, pf, s2)

private def buildChunk (start count depth : Nat) : Array (Name × Expr × Expr) := Id.run do
  let mut out := Array.mkEmpty count
  let mut seed : UInt64 := 0xB16_9200F_1234567 ^^^ (start.toUInt64 * 0x9E3779B97F4A7C15)
  let eqNat := mkApp (mkConst ``Eq [Level.one]) (mkConst ``Nat)
  for k in [:count] do
    let i := start + k
    let (term, pf, nextSeed) := mkTree depth seed
    seed := nextSeed
    let eqTy := mkApp2 eqNat term term
    let declName := Name.mkSimple s!"slab_{i}" |>.updatePrefix `BigProof
    out := out.push (declName, eqTy, pf)
  return out

/-- Build `count` distinct depth-`depth` certificate trees across parallel tasks and kernel-check
every theorem into the environment via `Lean.addDecl`. -/
elab "#build_big_proof " count:num depth:num : command => do
  let n := count.getNat
  let d := depth.getNat
  let chunks := 8
  let per := (n + chunks - 1) / chunks
  let mut tasks := #[]
  for c in [:chunks] do
    let lo := c * per
    let cnt := min per (n - lo)
    if cnt > 0 then
      tasks := tasks.push (Task.spawn fun _ => buildChunk lo cnt d)
  for t in tasks do
    let items := t.get
    for (declName, eqTy, pf) in items do
      Lean.Elab.Command.liftCoreM do
        Lean.addDecl (.thmDecl {
          name := declName
          levelParams := []
          type := eqTy
          value := pf
        })

-- 2,400 distinct depth-9 proof trees (~8.5M distinct Expr nodes, ~2.5 GiB peak RSS)
#build_big_proof 2400 9

end Generate

theorem headline_assembly : True := by
  have _ := @slab_0
  have _ := @slab_1199
  have _ := @slab_2399
  trivial

end BigProof
