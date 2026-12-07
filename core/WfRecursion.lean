import Lean

/-!
# Well-founded recursion

Stresses the elaboration of definitions by well-founded recursion: `termination_by` measures,
automatic and explicit decreasing proofs, mutual and nested recursion, the `WellFounded.fix`
encoding, and the equation lemmas and functional induction principles that Lean derives from
it (generated on first use by `unfold`, `simp`, `rw` and `fun_induction`). The last part
generates a block of mutually recursive functions over mutually inductive types (after
`tests/elab_bench/mut_rec_wf.lean` in the Lean 4 repository; Copyright (c) the Lean FRO and
Lean 4 contributors, Apache License 2.0).
-/


set_option Elab.async false
set_option maxHeartbeats 0

namespace WF

def ack : Nat → Nat → Nat
  | 0, n => n + 1
  | m + 1, 0 => ack m 1
  | m + 1, n + 1 => ack m (ack (m + 1) n)
termination_by m n => (m, n)

theorem ack_pos (m n : Nat) : 0 < ack m n := by
  fun_induction ack m n <;> omega

theorem ack_gt (m n : Nat) : n < ack m n := by
  fun_induction ack m n <;> omega

def gcd' (a b : Nat) : Nat :=
  if b = 0 then a else gcd' b (a % b)
termination_by b
decreasing_by exact Nat.mod_lt _ (by omega)

theorem gcd'_dvd (a b : Nat) : gcd' a b ∣ a ∧ gcd' a b ∣ b := by
  fun_induction gcd' a b with
  | case1 a => simp
  | case2 a b _ ih =>
    obtain ⟨h1, h2⟩ := ih
    exact ⟨(Nat.dvd_mod_iff h1).mp h2, h1⟩

def log2' (n : Nat) : Nat :=
  if n < 2 then 0 else 1 + log2' (n / 2)
termination_by n
decreasing_by omega

theorem log2'_le (n : Nat) : log2' n ≤ n := by
  fun_induction log2' n <;> omega

def binSearch (a : Array Nat) (x : Nat) (lo hi : Nat) : Option Nat :=
  if h : lo < hi then
    let mid := (lo + hi) / 2
    if a[mid]! = x then some mid
    else if a[mid]! < x then binSearch a x (mid + 1) hi
    else binSearch a x lo mid
  else none
termination_by hi - lo

theorem binSearch_lt (a : Array Nat) (x lo hi i : Nat) (h : binSearch a x lo hi = some i) :
    i < hi := by
  fun_induction binSearch a x lo hi <;> simp_all <;> omega

def merge : List Nat → List Nat → List Nat
  | [], ys => ys
  | xs, [] => xs
  | x :: xs, y :: ys => if x ≤ y then x :: merge xs (y :: ys) else y :: merge (x :: xs) ys
termination_by xs ys => xs.length + ys.length

theorem merge_length (xs ys : List Nat) : (merge xs ys).length = xs.length + ys.length := by
  fun_induction merge xs ys <;> simp_all <;> omega

def msort (xs : List Nat) : List Nat :=
  if h : xs.length < 2 then xs
  else
    let l := xs.take (xs.length / 2)
    let r := xs.drop (xs.length / 2)
    merge (msort l) (msort r)
termination_by xs.length
decreasing_by all_goals simp only [List.length_take, List.length_drop]; omega

theorem msort_length (xs : List Nat) : (msort xs).length = xs.length := by
  fun_induction msort xs with
  | case1 => rfl
  | case2 xs h l r ihl ihr =>
    rw [merge_length, ihl, ihr]
    simp [l, r]
    omega

mutual
def isEven : Nat → Bool
  | 0 => true
  | n + 1 => isOdd n
termination_by n => n
def isOdd : Nat → Bool
  | 0 => false
  | n + 1 => isEven n
termination_by n => n
end

theorem isEven_add_two (n : Nat) : isEven (n + 2) = isEven n := by
  simp [isEven, isOdd]

theorem isEven_iff (n : Nat) : isEven n = (n % 2 == 0) := by
  induction n using Nat.strongRecOn with
  | ind n ih =>
    match n with
    | 0 => simp [isEven]
    | 1 => simp [isEven, isOdd]
    | n + 2 => rw [isEven_add_two, ih n (by omega)]; simp [Nat.add_mod_right]

inductive Rose where
  | node (val : Nat) (children : List Rose)

def Rose.sum : Rose → Nat
  | .node v cs => v + (cs.map Rose.sum).sum
termination_by r => sizeOf r

def Rose.size : Rose → Nat
  | .node _ cs => 1 + (cs.map Rose.size).sum
termination_by r => sizeOf r

theorem Rose.size_pos (r : Rose) : 0 < r.size := by
  cases r with
  | node v cs => rw [Rose.size]; omega

def interleave : List Nat → List Nat → List Nat
  | [], ys => ys
  | x :: xs, ys => x :: interleave ys xs
termination_by xs ys => xs.length + ys.length

theorem interleave_length (xs ys : List Nat) :
    (interleave xs ys).length = xs.length + ys.length := by
  fun_induction interleave xs ys <;> simp_all <;> omega

def digits (b n : Nat) (hb : 2 ≤ b) : List Nat :=
  if n < b then [n] else (n % b) :: digits b (n / b) hb
termination_by n
decreasing_by exact Nat.div_lt_self (by omega) (by omega)

theorem digits_ne_nil (b n : Nat) (hb : 2 ≤ b) : digits b n hb ≠ [] := by
  unfold digits; split <;> simp

theorem digits_lt (b n : Nat) (hb : 2 ≤ b) : ∀ d ∈ digits b n hb, d < b := by
  fun_induction digits b n hb with
  | case1 n h => simpa using h
  | case2 n h ih =>
    intro d hd
    simp only [List.mem_cons] at hd
    rcases hd with rfl | hd
    · exact Nat.mod_lt _ (by omega)
    · exact ih d hd

end WF

namespace WF.Generated

open Lean Elab Command Parser.Command Parser.Term

def mkIndIdent (idx : Nat) : Ident := mkIdent <| Name.mkSimple s!"S{idx}"
def mkQualCtor (indIdx : Nat) (c : String) : Ident :=
  mkIdent <| (Name.mkSimple s!"S{indIdx}").str c
def mkBaseCtorStr (idx : Nat) : String := s!"base{idx}"
def mkBaseCtorIdent (idx : Nat) : Ident := mkIdent <| Name.mkSimple (mkBaseCtorStr idx)
def mkIndCtorStr (idx : Nat) : String := s!"ind{idx}"
def mkIndCtorIdent (idx : Nat) : Ident := mkIdent <| Name.mkSimple (mkIndCtorStr idx)
def mkFnIdent (idx : Nat) : Ident := mkIdent <| Name.mkSimple s!"f{idx}"

/--
`#wf_gen ns dt base ind` creates `dt` mutually inductive types with `base` nullary and `ind`
unary recursive constructors each, and `dt` mutually recursive functions over them defined by
well-founded recursion on `sizeOf`.
-/
syntax (name := wfGen) "#wf_gen " ident num num num : command

@[command_elab wfGen]
def wfGenImpl : CommandElab := fun stx => do
  match stx with
  | `(#wf_gen $ns:ident $datatypeCount $baseCount $indCount) =>
    let datatypeCount := datatypeCount.getNat
    let baseCount := baseCount.getNat
    let indCount := indCount.getNat
    let mkInd (dtIdx : Nat) : CommandElabM Command := do
      let dt := mkIndIdent dtIdx
      let baseCases ← Array.ofFnM (n := baseCount) fun cIdx =>
        let base := mkBaseCtorIdent cIdx
        `(ctor| | $base:ident : $dt)
      let indCases ← Array.ofFnM (n := indCount) fun cIdx =>
        let ctor := mkIndCtorIdent cIdx.val
        let ind := mkIndIdent ((dtIdx + cIdx.val) % datatypeCount)
        `(ctor| | $ctor:ident : $ind → $dt)
      `(inductive $dt where
        $baseCases:ctor*
        $indCases:ctor*)
    let decls ← Array.ofFnM (n := datatypeCount) fun i => mkInd i.val
    elabCommand =<< `(namespace $ns
      mutual
      $decls:command*
      end
      end $ns)
    let mkRec (dtIdx : Nat) : CommandElabM Command := do
      let recName := mkFnIdent dtIdx
      let indName := mkIndIdent dtIdx
      let baseCases ← Array.ofFnM (n := baseCount) fun cIdx =>
        let base := mkQualCtor dtIdx (mkBaseCtorStr cIdx.val)
        `(matchAltExpr| | $base:ident => $base)
      let indCases ← Array.ofFnM (n := indCount) fun cIdx =>
        let ctor := mkQualCtor dtIdx (mkIndCtorStr cIdx.val)
        let fi := mkFnIdent ((dtIdx + cIdx.val) % datatypeCount)
        `(matchAltExpr| | $ctor:ident i => $ctor ($fi i))
      `(def $recName (x : $indName) : $indName :=
          match x with
          $baseCases:matchAlt*
          $indCases:matchAlt*
        termination_by sizeOf x)
    let decls ← Array.ofFnM (n := datatypeCount) fun i => mkRec i.val
    elabCommand =<< `(namespace $ns
      mutual
      $decls:command*
      end
      end $ns)
  | _ => throwUnsupportedSyntax

#wf_gen G 2 1 64
#wf_gen H 3 2 24
#wf_gen I 4 2 32
#wf_gen J 2 1 80

end WF.Generated
