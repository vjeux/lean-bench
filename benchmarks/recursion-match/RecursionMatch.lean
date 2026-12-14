import Lean

/-!
# Structural recursion and big pattern matches

Stresses the match compiler and structural recursion: an expression language with many
constructors and functions on it defined by structural recursion with nested, overlapping
patterns (compiled through `casesOn`/`brecOn`), proofs by induction that use the equation
lemmas and match splitters Lean generates for them, and generated matches with hundreds of
alternatives: nested constructor patterns n×n deep (after `tests/elab_bench/big_match.lean`)
and many `Nat` literal patterns (after `tests/elab_bench/big_match_nat.lean`) in the Lean 4
repository (Copyright (c) the Lean FRO and Lean 4 contributors, Apache License 2.0).
-/

set_option Elab.async false
set_option maxHeartbeats 0
set_option maxRecDepth 10000

namespace Structural

inductive Expr where
  | num (n : Nat)
  | var (i : Nat)
  | neg (e : Expr)
  | add (a b : Expr)
  | sub (a b : Expr)
  | mul (a b : Expr)
  | div (a b : Expr)
  | mod (a b : Expr)
  | min (a b : Expr)
  | max (a b : Expr)
  | ite (c t e : Expr)
  | eq (a b : Expr)
  | lt (a b : Expr)
  | le (a b : Expr)
  | not (e : Expr)
  | and (a b : Expr)
  | or (a b : Expr)
  | letE (v b : Expr)
  | double (e : Expr)
  | half (e : Expr)
  | succ (e : Expr)
  | pred (e : Expr)
  | sq (e : Expr)
  | sum3 (a b c : Expr)
  deriving Inhabited

namespace Expr

def eval (env : List Int) : Expr → Int
  | num n => n
  | var i => env.getD i 0
  | neg e => - eval env e
  | add a b => eval env a + eval env b
  | sub a b => eval env a - eval env b
  | mul a b => eval env a * eval env b
  | div a b => eval env a / eval env b
  | mod a b => eval env a % eval env b
  | min a b => Min.min (eval env a) (eval env b)
  | max a b => Max.max (eval env a) (eval env b)
  | ite c t e => if eval env c ≠ 0 then eval env t else eval env e
  | eq a b => if eval env a = eval env b then 1 else 0
  | lt a b => if eval env a < eval env b then 1 else 0
  | le a b => if eval env a ≤ eval env b then 1 else 0
  | not e => if eval env e = 0 then 1 else 0
  | and a b => if eval env a ≠ 0 ∧ eval env b ≠ 0 then 1 else 0
  | or a b => if eval env a ≠ 0 ∨ eval env b ≠ 0 then 1 else 0
  | letE v b => eval (eval env v :: env) b
  | double e => 2 * eval env e
  | half e => eval env e / 2
  | succ e => eval env e + 1
  | pred e => eval env e - 1
  | sq e => eval env e * eval env e
  | sum3 a b c => eval env a + eval env b + eval env c

def size : Expr → Nat
  | num _ | var _ => 1
  | neg e | not e | double e | half e | succ e | pred e | sq e => size e + 1
  | add a b | sub a b | mul a b | div a b | mod a b | min a b | max a b | eq a b | lt a b
  | le a b | and a b | or a b | letE a b => size a + size b + 1
  | ite a b c | sum3 a b c => size a + size b + size c + 1

def depth : Expr → Nat
  | num _ | var _ => 0
  | neg e | not e | double e | half e | succ e | pred e | sq e => depth e + 1
  | add a b | sub a b | mul a b | div a b | mod a b | min a b | max a b | eq a b | lt a b
  | le a b | and a b | or a b | letE a b => Max.max (depth a) (depth b) + 1
  | ite a b c | sum3 a b c => Max.max (Max.max (depth a) (depth b)) (depth c) + 1

/-- Local simplifications with nested, overlapping patterns. -/
def simp1 : Expr → Expr
  | add (num 0) e | add e (num 0) | sub e (num 0) | mul (num 1) e | mul e (num 1) => e
  | mul (num 0) _ | mul _ (num 0) => num 0
  | add (num a) (num b) => num (a + b)
  | mul (num a) (num b) => num (a * b)
  | neg (neg e) | not (not (not e)) => e
  | double (num n) => num (2 * n)
  | succ (pred (succ e)) => succ e
  | ite (num 0) _ e => e
  | ite (num (_ + 1)) t _ => t
  | sum3 (num 0) b c => add b c
  | sum3 a (num 0) c => add a c
  | sum3 a b (num 0) => add a b
  | min (num a) (num b) => num (Nat.min a b)
  | max (num a) (num b) => num (Nat.max a b)
  | e => e

/-- `simp1` everywhere, bottom-up. -/
def simpAll : Expr → Expr
  | num n => num n
  | var i => var i
  | neg e => simp1 (neg (simpAll e))
  | add a b => simp1 (add (simpAll a) (simpAll b))
  | sub a b => simp1 (sub (simpAll a) (simpAll b))
  | mul a b => simp1 (mul (simpAll a) (simpAll b))
  | div a b => div (simpAll a) (simpAll b)
  | mod a b => mod (simpAll a) (simpAll b)
  | min a b => simp1 (min (simpAll a) (simpAll b))
  | max a b => simp1 (max (simpAll a) (simpAll b))
  | ite c t e => simp1 (ite (simpAll c) (simpAll t) (simpAll e))
  | eq a b => eq (simpAll a) (simpAll b)
  | lt a b => lt (simpAll a) (simpAll b)
  | le a b => le (simpAll a) (simpAll b)
  | not e => simp1 (not (simpAll e))
  | and a b => and (simpAll a) (simpAll b)
  | or a b => or (simpAll a) (simpAll b)
  | letE v b => letE (simpAll v) (simpAll b)
  | double e => simp1 (double (simpAll e))
  | half e => half (simpAll e)
  | succ e => simp1 (succ (simpAll e))
  | pred e => pred (simpAll e)
  | sq e => sq (simpAll e)
  | sum3 a b c => simp1 (sum3 (simpAll a) (simpAll b) (simpAll c))

theorem size_pos (e : Expr) : 0 < e.size := by
  cases e <;> simp [size] <;> omega

theorem depth_lt_size (e : Expr) : e.depth < e.size := by
  induction e <;> simp only [depth, size] <;> omega

theorem simp1_size_le (e : Expr) : (simp1 e).size ≤ e.size := by
  unfold simp1
  split <;> (try simp only [size]) <;> omega

theorem simpAll_size_le (e : Expr) : (simpAll e).size ≤ e.size := by
  induction e <;> simp only [simpAll] <;>
    first
    | (refine Nat.le_trans (simp1_size_le _) ?_; simp only [size]; omega)
    | (simp only [size]; omega)

theorem simpAll_num (n : Nat) : simpAll (num n) = num n := rfl

theorem eval_simpAll_example :
    (simpAll (add (mul (num 1) (var 0)) (sum3 (num 0) (num 2) (num 3)))).eval [5] = 10 := by
  decide

end Expr

end Structural

namespace Structural.Generated

open Lean Elab Command Parser.Command Parser.Term

def mkCtorIdent (idx : Nat) : Ident := mkIdent <| Name.mkSimple s!"base{idx}"

/--
`#nested_match_gen T f n` creates an inductive type `T α` with `n` unary constructors and a
function `f` matching on `T (T Nat)` with all n×n nested constructor patterns.
-/
syntax (name := nestedMatchGen) "#nested_match_gen " ident ident num : command

@[command_elab nestedMatchGen]
def nestedMatchGenImpl : CommandElab := fun stx => do
  match stx with
  | `(#nested_match_gen $t $f $n) =>
    let n := n.getNat
    let cons ← Array.ofFnM (n := n) fun i =>
      let con := mkCtorIdent i
      `(ctor| | $con:ident : α → $t:ident α)
    let idecl ← `(inductive $t:ident (α : Type) where
        $cons:ctor*)
    let mut cases : TSyntaxArray ``matchAlt := #[]
    for i in [:n] do
      for j in [:n] do
        cases := cases.push (← `(matchAltExpr| | .$(mkCtorIdent i):ident (.$(mkCtorIdent j):ident m) => m + $(Syntax.mkNatLit (i * n + j))))
    let fdecl ← `(def $f:ident (x : $t:ident ($t:ident Nat)) : Nat :=
        match x with
        $cases:matchAlt*)
    elabCommand idecl
    elabCommand fdecl
  | _ => throwUnsupportedSyntax

/--
`#nat_match_gen f n` creates `f : Nat → Nat` matching on `n` non-contiguous literals.
-/
syntax (name := natMatchGen) "#nat_match_gen " ident num : command

@[command_elab natMatchGen]
def natMatchGenImpl : CommandElab := fun stx => do
  match stx with
  | `(#nat_match_gen $f $n) =>
    let n := n.getNat
    let mut ms := #[]
    let mut j := 0
    for _ in [:n] do
      ms := ms.push (ms.size + j)
      j := j + ms.size
    let cases ← ms.mapIdxM fun i m =>
      `(matchAltExpr| | $(Syntax.mkNatLit m) => $(Syntax.mkNatLit i))
    let cases := cases.push (← `(matchAltExpr| | _ => $(Syntax.mkNatLit n)))
    elabCommand (← `(def $f:ident : Nat → Nat
        $cases:matchAlt*))
  | _ => throwUnsupportedSyntax

#nested_match_gen T f 18
example := @f.match_1.splitter

#nat_match_gen g 150
example := @g.match_1.splitter
example := @g.match_1.eq_1

end Structural.Generated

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
