/-!
# Kernel reduction & structural edge-case stress

Stresses Lean's kernel (`decide +kernel`, `whnf`, `isDefEq`, `instantiate_rev`, `try_eta_struct`):
1. `decide` and `decide +kernel` on primes, `Fin` quantifiers, sorting, and Collatz bounds,
2. kernel-checked rational/integer interval-arithmetic certificates (no `native_decide`,
   modeled on large computer-assisted numerical proofs),
3. deep `let`-chain DAGs (stressing `instantiate_rev` scratch maps and free-variable collection),
4. nested structure-eta towers (stressing `try_eta_struct` exponential blowups).
-/

set_option Elab.async false
set_option maxRecDepth 200000
set_option maxHeartbeats 0

namespace Primes

def noDivisorUpTo (p : Nat) : Nat → Bool
  | 0 => true
  | 1 => true
  | m + 1 => p % (m + 1) != 0 && noDivisorUpTo p m

def isPrime (p : Nat) : Bool := 2 ≤ p && noDivisorUpTo p (p - 1)

theorem prime_7919 : isPrime 7919 = true := by decide +kernel
theorem prime_2003 : isPrime 2003 = true := by decide

def primeCount : Nat → Nat
  | 0 => 0
  | n + 1 => primeCount n + if isPrime n then 1 else 0

theorem primeCount_400 : primeCount 400 = 78 := by decide +kernel

end Primes

namespace FinQuant

theorem mul_comm_fin : ∀ a b : Fin 40, a * b = b * a := by decide
theorem add_assoc_fin : ∀ a b c : Fin 16, a + b + c = a + (b + c) := by decide
theorem distrib_fin : ∀ a b c : Fin 20, a * (b + c) = a * b + a * c := by decide +kernel

end FinQuant

namespace IntervalCert

/-- Dyadic rational interval `[lo, hi] / 2^16`. -/
structure Iv where
  lo : Int
  hi : Int
  deriving DecidableEq

def ivAdd (a b : Iv) : Iv := ⟨a.lo + b.lo, a.hi + b.hi⟩

def ivSub (a b : Iv) : Iv := ⟨a.lo - b.hi, a.hi - b.lo⟩

def ivMul (a b : Iv) : Iv :=
  let p1 := a.lo * b.lo
  let p2 := a.lo * b.hi
  let p3 := a.hi * b.lo
  let p4 := a.hi * b.hi
  let lo := min (min p1 p2) (min p3 p4)
  let hi := max (max p1 p2) (max p3 p4)
  ⟨lo / 65536 - 1, hi / 65536 + 1⟩

/-- Evaluate `p(x) = x^4 - 2*x^2 + 3*x + 2` in interval arithmetic on `[a, b]`. -/
def evalPoly (x : Iv) : Iv :=
  let x2 := ivMul x x
  let x4 := ivMul x2 x2
  let twoX2 := ⟨2 * x2.lo, 2 * x2.hi⟩
  let threeX := ⟨3 * x.lo, 3 * x.hi⟩
  let c2 := ⟨2 * 65536, 2 * 65536⟩
  ivAdd (ivSub x4 twoX2) (ivAdd threeX c2)

/-- Subdivide `[lo, hi]` into `n` sub-intervals and verify `evalPoly > 0` on every slab (structural recursion for kernel reduction). -/
def checkSlabsGo (hi step : Int) : Nat → Int → Bool
  | 0, _ => true
  | 1, cur => (evalPoly ⟨cur, hi⟩).lo > 0
  | rem + 1, cur =>
    let nxt := cur + step
    if (evalPoly ⟨cur, nxt⟩).lo > 0 then checkSlabsGo hi step rem nxt else false

def checkSlabs (lo hi : Int) (n : Nat) : Bool :=
  checkSlabsGo hi ((hi - lo) / (n : Int)) n lo

/-- Check polynomial positivity across 400 interval slabs inside the kernel (no `native_decide`). -/
theorem poly_pos_interval_cert : checkSlabs (-32768) 131072 400 = true := by
  decide +kernel

end IntervalCert

namespace NestedStructEta

structure Box (α : Type) where
  val : α
  tag : Nat

abbrev Tower1 := Box Nat
abbrev Tower2 := Box Tower1
abbrev Tower3 := Box Tower2
abbrev Tower4 := Box Tower3
abbrev Tower5 := Box Tower4
abbrev Tower6 := Box Tower5
abbrev Tower7 := Box Tower6
abbrev Tower8 := Box Tower7

def mkTower8 (n : Nat) : Tower8 :=
  ⟨⟨⟨⟨⟨⟨⟨⟨n, 1⟩, 2⟩, 3⟩, 4⟩, 5⟩, 6⟩, 7⟩, 8⟩

def rebuildTower8 (t : Tower8) : Tower8 :=
  ⟨⟨⟨⟨⟨⟨⟨⟨t.val.val.val.val.val.val.val.val, t.val.val.val.val.val.val.val.tag⟩,
    t.val.val.val.val.val.val.tag⟩, t.val.val.val.val.val.tag⟩, t.val.val.val.val.tag⟩,
    t.val.val.val.tag⟩, t.val.val.tag⟩, t.val.tag⟩, t.tag⟩

theorem tower8_eta (t : Tower8) : rebuildTower8 t = t := rfl
theorem tower8_eta_chain (t : Tower8) :
    rebuildTower8 (rebuildTower8 (rebuildTower8 (rebuildTower8 t))) = t := rfl

end NestedStructEta

namespace DeepLetDag

/-- Shared DAG of `let`-bindings: exponential as a tree, linear as a DAG. -/
def dagStep (x : Nat) : Nat :=
  let a0 := x + 1
  let a1 := a0 + a0
  let a2 := a1 + a1
  let a3 := a2 + a2
  let a4 := a3 + a3
  let a5 := a4 + a4
  let a6 := a5 + a5
  let a7 := a6 + a6
  let a8 := a7 + a7
  let a9 := a8 + a8
  let a10 := a9 + a9
  let a11 := a10 + a10
  let a12 := a11 + a11
  let a13 := a12 + a12
  let a14 := a13 + a13
  let a15 := a14 + a14
  a15

theorem dagStep_eq (x : Nat) : dagStep x = 32768 * (x + 1) := by
  dsimp only [dagStep]
  omega

theorem dagStep_check_200 : (List.range 200).all (fun n => dagStep n == 32768 * (n + 1)) = true := by
  decide +kernel

end DeepLetDag
