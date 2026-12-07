/-!
# Compiled executable

The programs of `../Interpreter.lean` (adapted from `tests/compile_bench` in the Lean 4
repository; Copyright (c) Microsoft Corporation, the Lean FRO and Lean 4 contributors, Apache
License 2.0), compiled to native code by `lake build` and run at larger sizes. This measures the
code the compiler generates and the runtime (allocation, reference counting, destructive
updates).
-/

namespace BinaryTrees

inductive Tree where
  | nil
  | node (l r : Tree)

instance : Inhabited Tree := ⟨.nil⟩

-- The extra argument defeats common subexpression elimination.
partial def make' (n d : UInt32) : Tree :=
  if d = 0 then .node .nil .nil
  else .node (make' n (d - 1)) (make' (n + 1) (d - 1))

def make (d : UInt32) : Tree := make' d d

def check : Tree → UInt32
  | .nil => 0
  | .node l r => 1 + check l + check r

partial def sumT (d i t : UInt32) : UInt32 :=
  if i = 0 then t
  else sumT d (i - 1) (t + check (make d))

/-- The binary-trees workload (benchmarks game) for maximum depth `n`, as one checksum. -/
def run (n : Nat) : UInt32 := Id.run do
  let minN := 4
  let maxN := max (minN + 2) n
  let mut acc := check (make (.ofNat (maxN + 1)))
  let long := make (.ofNat maxN)
  let mut d := minN
  while d ≤ maxN do
    acc := acc + sumT (.ofNat d) (.ofNat (2 ^ (maxN - d + minN))) 0
    d := d + 2
  return acc + check long

end BinaryTrees

/-
The red-black tree below is adapted from `tests/compile_bench/rbmap.lean` of the Lean 4 repository,
whose header reads:

Copyright (c) 2017 Microsoft Corporation. All rights reserved.
Released under Apache 2.0 license as described in the file LICENSE.
Authors: Leonardo de Moura, Sebastian Ullrich
-/

namespace RBMap

inductive Color where
  | red | black

inductive Tree where
  | leaf
  | node : Color → Tree → Nat → Bool → Tree → Tree

def fold (f : Nat → Bool → σ → σ) : Tree → σ → σ
  | .leaf, b => b
  | .node _ l k v r, b => fold f r (f k v (fold f l b))

@[inline]
def balance1 : Nat → Bool → Tree → Tree → Tree
  | kv, vv, t, .node _ (.node .red l kx vx r₁) ky vy r₂ =>
    .node .red (.node .black l kx vx r₁) ky vy (.node .black r₂ kv vv t)
  | kv, vv, t, .node _ l₁ ky vy (.node .red l₂ kx vx r) =>
    .node .red (.node .black l₁ ky vy l₂) kx vx (.node .black r kv vv t)
  | kv, vv, t, .node _ l ky vy r => .node .black (.node .red l ky vy r) kv vv t
  | _, _, _, _ => .leaf

@[inline]
def balance2 : Tree → Nat → Bool → Tree → Tree
  | t, kv, vv, .node _ (.node .red l kx₁ vx₁ r₁) ky vy r₂ =>
    .node .red (.node .black t kv vv l) kx₁ vx₁ (.node .black r₁ ky vy r₂)
  | t, kv, vv, .node _ l₁ ky vy (.node .red l₂ kx₂ vx₂ r₂) =>
    .node .red (.node .black t kv vv l₁) ky vy (.node .black l₂ kx₂ vx₂ r₂)
  | t, kv, vv, .node _ l ky vy r => .node .black t kv vv (.node .red l ky vy r)
  | _, _, _, _ => .leaf

def isRed : Tree → Bool
  | .node .red .. => true
  | _ => false

def ins (kx : Nat) (vx : Bool) : Tree → Tree
  | .leaf => .node .red .leaf kx vx .leaf
  | .node .red a ky vy b =>
    if kx < ky then .node .red (ins kx vx a) ky vy b
    else if kx = ky then .node .red a kx vx b
    else .node .red a ky vy (ins kx vx b)
  | .node .black a ky vy b =>
    if kx < ky then
      if isRed a then balance1 ky vy b (ins kx vx a)
      else .node .black (ins kx vx a) ky vy b
    else if kx = ky then .node .black a kx vx b
    else if isRed b then balance2 a ky vy (ins kx vx b)
    else .node .black a ky vy (ins kx vx b)

def setBlack : Tree → Tree
  | .node _ l k v r => .node .black l k v r
  | e => e

def insert (k : Nat) (v : Bool) (t : Tree) : Tree :=
  if isRed t then setBlack (ins k v t) else ins k v t

def mkMapAux : Nat → Tree → Tree
  | 0, m => m
  | n + 1, m => mkMapAux n (insert n (n % 10 = 0) m)

/-- Insert `n` keys, then count the entries whose value is `true`. -/
def run (n : Nat) : Nat :=
  fold (fun _ v r => if v then r + 1 else r) (mkMapAux n .leaf) 0

end RBMap

namespace Deriv

inductive Expr where
  | val : Int → Expr
  | var : String → Expr
  | add : Expr → Expr → Expr
  | mul : Expr → Expr → Expr
  | pow : Expr → Expr → Expr
  | ln : Expr → Expr

namespace Expr

partial def pown : Int → Int → Int
  | _, 0 => 1
  | a, 1 => a
  | a, n =>
    let b := pown a (n / 2)
    b * b * (if n % 2 = 0 then 1 else a)

partial def add' : Expr → Expr → Expr
  | val n, val m => val (n + m)
  | val 0, f => f
  | f, val 0 => f
  | f, val n => add' (val n) f
  | val n, add (val m) f => add' (val (n + m)) f
  | f, add (val n) g => add' (val n) (add' f g)
  | add f g, h => add' f (add' g h)
  | f, g => add f g

partial def mul' : Expr → Expr → Expr
  | val n, val m => val (n * m)
  | val 0, _ => val 0
  | _, val 0 => val 0
  | val 1, f => f
  | f, val 1 => f
  | f, val n => mul' (val n) f
  | val n, mul (val m) f => mul' (val (n * m)) f
  | f, mul (val n) g => mul' (val n) (mul' f g)
  | mul f g, h => mul' f (mul' g h)
  | f, g => mul f g

def pow' : Expr → Expr → Expr
  | val m, val n => val (pown m n)
  | _, val 0 => val 1
  | f, val 1 => f
  | val 0, _ => val 0
  | f, g => pow f g

def ln' : Expr → Expr
  | val 1 => val 0
  | f => ln f

def d (x : String) : Expr → Expr
  | val _ => val 0
  | var y => if x = y then val 1 else val 0
  | add f g => add' (d x f) (d x g)
  | mul f g => add' (mul' f (d x g)) (mul' g (d x f))
  | pow f g => mul' (pow' f g) (add' (mul' (mul' g (d x f)) (pow' f (val (-1)))) (mul' (ln' f) (d x g)))
  | ln f => mul' (d x f) (pow' f (val (-1)))

def count : Expr → UInt32
  | val _ => 1
  | var _ => 1
  | add f g => count f + count g
  | mul f g => count f + count g
  | pow f g => count f + count g
  | ln f => count f

end Expr

/-- Differentiate `x ^ x` `n` times; the sum of the sizes of the derivatives. -/
def run (n : Nat) : UInt32 := Id.run do
  let mut f := Expr.pow (.var "x") (.var "x")
  let mut total : UInt32 := 0
  for _ in [0:n] do
    f := Expr.d "x" f
    total := total + Expr.count f
  return total

end Deriv

namespace ConstFold

inductive Expr where
  | var : Nat → Expr
  | val : Nat → Expr
  | add : Expr → Expr → Expr
  | mul : Expr → Expr → Expr

namespace Expr

def mkExpr : Nat → Nat → Expr
  | 0, v => if v = 0 then var 1 else val v
  | n + 1, v => add (mkExpr n (v + 1)) (mkExpr n (v - 1))

def appendAdd : Expr → Expr → Expr
  | add e₁ e₂, e₃ => add e₁ (appendAdd e₂ e₃)
  | e₁, e₂ => add e₁ e₂

def appendMul : Expr → Expr → Expr
  | mul e₁ e₂, e₃ => mul e₁ (appendMul e₂ e₃)
  | e₁, e₂ => mul e₁ e₂

def reassoc : Expr → Expr
  | add e₁ e₂ => appendAdd (reassoc e₁) (reassoc e₂)
  | mul e₁ e₂ => appendMul (reassoc e₁) (reassoc e₂)
  | e => e

def constFolding : Expr → Expr
  | add e₁ e₂ =>
    let e₁ := constFolding e₁
    let e₂ := constFolding e₂
    match e₁, e₂ with
    | val a, val b => val (a + b)
    | val a, add e (val b) => add (val (a + b)) e
    | val a, add (val b) e => add (val (a + b)) e
    | _, _ => add e₁ e₂
  | mul e₁ e₂ =>
    let e₁ := constFolding e₁
    let e₂ := constFolding e₂
    match e₁, e₂ with
    | val a, val b => val (a * b)
    | val a, mul e (val b) => mul (val (a * b)) e
    | val a, mul (val b) e => mul (val (a * b)) e
    | _, _ => mul e₁ e₂
  | e => e

def eval : Expr → Nat
  | var _ => 0
  | val v => v
  | add l r => eval l + eval r
  | mul l r => eval l * eval r

end Expr

/-- Evaluate a tree of size 2^n (leaves counting from `v`) before and after reassociation and
constant folding. -/
def run (n : Nat) (v : Nat := 1) : Nat × Nat :=
  let e := Expr.mkExpr n v
  (e.eval, (Expr.constFolding (Expr.reassoc e)).eval)

end ConstFold

namespace QSort

abbrev Elem := UInt32

def badRand (seed : Elem) : Elem := seed * 1664525 + 1013904223

def mkRandomArray : Nat → Elem → Array Elem → Array Elem
  | 0, _, as => as
  | i + 1, seed, as => mkRandomArray i (badRand seed) (as.push seed)

@[specialize] partial def partitionAux [Inhabited α] (lt : α → α → Bool) (hi : Nat) (pivot : α)
    (as : Array α) (i j : Nat) : Nat × Array α :=
  if j < hi then
    if lt as[j]! pivot then
      partitionAux lt hi pivot (as.swapIfInBounds i j) (i + 1) (j + 1)
    else
      partitionAux lt hi pivot as i (j + 1)
  else
    (i, as.swapIfInBounds i hi)

@[inline] def partition [Inhabited α] (as : Array α) (lt : α → α → Bool) (lo hi : Nat) :
    Nat × Array α :=
  let mid := (lo + hi) / 2
  let as := if lt as[mid]! as[lo]! then as.swapIfInBounds lo mid else as
  let as := if lt as[hi]! as[lo]! then as.swapIfInBounds lo hi else as
  let as := if lt as[mid]! as[hi]! then as.swapIfInBounds mid hi else as
  partitionAux lt hi as[hi]! as lo lo

@[specialize] partial def qsortAux [Inhabited α] (lt : α → α → Bool) (as : Array α)
    (low high : Nat) : Array α :=
  if low < high then
    let (mid, as) := partition as lt low high
    qsortAux lt (qsortAux lt as low mid) (mid + 1) high
  else as

def sorted (a : Array Elem) : Bool := Id.run do
  for i in [1:a.size] do
    if a[i - 1]! > a[i]! then return false
  return true

/-- Sort random arrays of sizes `0 … n-1`; a checksum, or 0 if one is not sorted. -/
def run (n : Nat) : UInt32 := Id.run do
  let mut acc : UInt32 := 0
  for i in [0:n] do
    let xs := mkRandomArray i (UInt32.ofNat i) #[]
    let ys := qsortAux (fun a b => a < b) xs 0 (xs.size - 1)
    if !sorted ys then return 0
    acc := acc + ys.foldl (· ^^^ ·) 0 + ys.size.toUInt32
  return acc

end QSort

/-- Runs every program. `args` optionally overrides the sizes: binary-trees depth, red-black
map keys, derivatives, constant-folding depth, constant-folding repetitions, quicksort arrays.
The sizes come from `args` at run time so that no result is a closed term the compiler could
precompute. -/
def main (args : List String) : IO UInt32 := do
  let sizes := args.map String.toNat!
  let size (i : Nat) (default : Nat) : Nat := sizes.getD i default
  IO.println s!"binarytrees {BinaryTrees.run (size 0 21)}"
  IO.println s!"rbmap {RBMap.run (size 1 6000000)}"
  IO.println s!"deriv {Deriv.run (size 2 10)}"
  let mut folded := (0, 0)
  for i in [0:size 4 10] do
    let (a, b) := ConstFold.run (size 3 20) (i + 1)
    folded := (folded.1 + a, folded.2 + b)
  IO.println s!"constfold {folded}"
  IO.println s!"qsort {QSort.run (size 5 8000)}"
  return 0
