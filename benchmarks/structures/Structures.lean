/-!
# Structure hierarchies

Stresses structures and classes built with `extends`: an algebraic hierarchy with diamonds
(each class reaches `Add'`, `Mul'`, `Zero'`, `One'` along several paths), its elaboration
(flattening parents, subobject and non-subobject projections), instances for `Int`, and for
products and function types one instance per class, each assembled from the instances of its
parents, as in Mathlib. Lemmas stated for different parents of the same instance are then used
at nested product and function types of growing size, so that unification compares instance
terms reached along different paths (projection reduction, structure eta, unfolding of
instances). Structure instances `{ s with … }`, default values and eta for a 47-field structure
with two levels of `extends` close the file.
-/

set_option Elab.async false
set_option maxHeartbeats 0
set_option synthInstance.maxSize 100000
set_option synthInstance.maxHeartbeats 0

namespace Hier

class Zero' (α : Type) where zero : α
class One' (α : Type) where one : α
class Add' (α : Type) where add : α → α → α
class Mul' (α : Type) where mul : α → α → α
class Neg' (α : Type) where neg : α → α
class LE' (α : Type) where le : α → α → Prop

instance (priority := low) [Add' α] : Add α := ⟨Add'.add⟩
instance (priority := low) [Mul' α] : Mul α := ⟨Mul'.mul⟩
instance (priority := low) [Neg' α] : Neg α := ⟨Neg'.neg⟩
instance (priority := low) [Zero' α] : OfNat α 0 := ⟨Zero'.zero⟩
instance (priority := low) [One' α] : OfNat α 1 := ⟨One'.one⟩
instance (priority := low) [LE' α] : LE α := ⟨LE'.le⟩

class AddSemigroup' (α : Type) extends Add' α where
  add_assoc : ∀ a b c : α, a + b + c = a + (b + c)
class Semigroup' (α : Type) extends Mul' α where
  mul_assoc : ∀ a b c : α, a * b * c = a * (b * c)
class AddCommSemigroup' (α : Type) extends AddSemigroup' α where
  add_comm : ∀ a b : α, a + b = b + a
class CommSemigroup' (α : Type) extends Semigroup' α where
  mul_comm : ∀ a b : α, a * b = b * a
class AddMonoid' (α : Type) extends AddSemigroup' α, Zero' α where
  zero_add : ∀ a : α, 0 + a = a
  add_zero : ∀ a : α, a + 0 = a
class Monoid' (α : Type) extends Semigroup' α, One' α where
  one_mul : ∀ a : α, 1 * a = a
  mul_one : ∀ a : α, a * 1 = a
class AddCommMonoid' (α : Type) extends AddMonoid' α, AddCommSemigroup' α
class CommMonoid' (α : Type) extends Monoid' α, CommSemigroup' α
class AddGroup' (α : Type) extends AddMonoid' α, Neg' α where
  neg_add_cancel : ∀ a : α, -a + a = 0
class AddCommGroup' (α : Type) extends AddGroup' α, AddCommMonoid' α
class Distrib' (α : Type) extends Add' α, Mul' α where
  left_distrib : ∀ a b c : α, a * (b + c) = a * b + a * c
  right_distrib : ∀ a b c : α, (a + b) * c = a * c + b * c
class MulZeroClass' (α : Type) extends Mul' α, Zero' α where
  zero_mul : ∀ a : α, 0 * a = 0
  mul_zero : ∀ a : α, a * 0 = 0
class Semiring' (α : Type) extends AddCommMonoid' α, Monoid' α, Distrib' α, MulZeroClass' α
class CommSemiring' (α : Type) extends Semiring' α, CommMonoid' α
class Ring' (α : Type) extends Semiring' α, AddCommGroup' α
class CommRing' (α : Type) extends Ring' α, CommSemiring' α
class Preorder' (α : Type) extends LE' α where
  le_refl : ∀ a : α, a ≤ a
  le_trans : ∀ a b c : α, a ≤ b → b ≤ c → a ≤ c
class PartialOrder' (α : Type) extends Preorder' α where
  le_antisymm : ∀ a b : α, a ≤ b → b ≤ a → a = b
class OrderedAddCommMonoid' (α : Type) extends AddCommMonoid' α, PartialOrder' α where
  add_le_add_left : ∀ a b : α, a ≤ b → ∀ c, c + a ≤ c + b
class OrderedSemiring' (α : Type) extends Semiring' α, OrderedAddCommMonoid' α where
  mul_le_mul_of_nonneg_left : ∀ a b c : α, a ≤ b → 0 ≤ c → c * a ≤ c * b
class OrderedCommRing' (α : Type) extends CommRing' α, OrderedSemiring' α

/-! `Int` -/

instance : OrderedCommRing' Int where
  add := (· + ·)
  mul := (· * ·)
  zero := 0
  one := 1
  neg := (- ·)
  le := (· ≤ ·)
  add_assoc := Int.add_assoc
  mul_assoc := Int.mul_assoc
  add_comm := Int.add_comm
  mul_comm := Int.mul_comm
  zero_add := Int.zero_add
  add_zero := Int.add_zero
  one_mul := Int.one_mul
  mul_one := Int.mul_one
  neg_add_cancel := Int.add_left_neg
  left_distrib := Int.mul_add
  right_distrib := Int.add_mul
  zero_mul := Int.zero_mul
  mul_zero := Int.mul_zero
  le_refl := Int.le_refl
  le_trans := fun _ _ _ => Int.le_trans
  le_antisymm := fun _ _ => Int.le_antisymm
  add_le_add_left := fun _ _ h c => Int.add_le_add_left h c
  mul_le_mul_of_nonneg_left := fun _ _ _ h hc => Int.mul_le_mul_of_nonneg_left h hc

/-! Products and functions, one instance per class as in Mathlib: each instance gets its
parents from the instances of the levels below. -/

section Prod

variable {α β : Type}

instance [Add' α] [Add' β] : Add' (α × β) := ⟨fun p q => (p.1 + q.1, p.2 + q.2)⟩
instance [Mul' α] [Mul' β] : Mul' (α × β) := ⟨fun p q => (p.1 * q.1, p.2 * q.2)⟩
instance [Zero' α] [Zero' β] : Zero' (α × β) := ⟨(0, 0)⟩
instance [One' α] [One' β] : One' (α × β) := ⟨(1, 1)⟩
instance [Neg' α] [Neg' β] : Neg' (α × β) := ⟨fun p => (-p.1, -p.2)⟩
instance [AddSemigroup' α] [AddSemigroup' β] : AddSemigroup' (α × β) where
  add_assoc a b c := Prod.ext (AddSemigroup'.add_assoc a.1 b.1 c.1) (AddSemigroup'.add_assoc a.2 b.2 c.2)
instance [Semigroup' α] [Semigroup' β] : Semigroup' (α × β) where
  mul_assoc a b c := Prod.ext (Semigroup'.mul_assoc a.1 b.1 c.1) (Semigroup'.mul_assoc a.2 b.2 c.2)
instance [AddCommSemigroup' α] [AddCommSemigroup' β] : AddCommSemigroup' (α × β) where
  add_comm a b := Prod.ext (AddCommSemigroup'.add_comm a.1 b.1) (AddCommSemigroup'.add_comm a.2 b.2)
instance [CommSemigroup' α] [CommSemigroup' β] : CommSemigroup' (α × β) where
  mul_comm a b := Prod.ext (CommSemigroup'.mul_comm a.1 b.1) (CommSemigroup'.mul_comm a.2 b.2)
instance [AddMonoid' α] [AddMonoid' β] : AddMonoid' (α × β) where
  zero_add a := Prod.ext (AddMonoid'.zero_add a.1) (AddMonoid'.zero_add a.2)
  add_zero a := Prod.ext (AddMonoid'.add_zero a.1) (AddMonoid'.add_zero a.2)
instance [Monoid' α] [Monoid' β] : Monoid' (α × β) where
  one_mul a := Prod.ext (Monoid'.one_mul a.1) (Monoid'.one_mul a.2)
  mul_one a := Prod.ext (Monoid'.mul_one a.1) (Monoid'.mul_one a.2)
instance [AddCommMonoid' α] [AddCommMonoid' β] : AddCommMonoid' (α × β) where
instance [CommMonoid' α] [CommMonoid' β] : CommMonoid' (α × β) where
instance [AddGroup' α] [AddGroup' β] : AddGroup' (α × β) where
  neg_add_cancel a := Prod.ext (AddGroup'.neg_add_cancel a.1) (AddGroup'.neg_add_cancel a.2)
instance [AddCommGroup' α] [AddCommGroup' β] : AddCommGroup' (α × β) where
instance [Distrib' α] [Distrib' β] : Distrib' (α × β) where
  left_distrib a b c := Prod.ext (Distrib'.left_distrib a.1 b.1 c.1) (Distrib'.left_distrib a.2 b.2 c.2)
  right_distrib a b c :=
    Prod.ext (Distrib'.right_distrib a.1 b.1 c.1) (Distrib'.right_distrib a.2 b.2 c.2)
instance [MulZeroClass' α] [MulZeroClass' β] : MulZeroClass' (α × β) where
  zero_mul a := Prod.ext (MulZeroClass'.zero_mul a.1) (MulZeroClass'.zero_mul a.2)
  mul_zero a := Prod.ext (MulZeroClass'.mul_zero a.1) (MulZeroClass'.mul_zero a.2)
instance [Semiring' α] [Semiring' β] : Semiring' (α × β) where
instance [CommSemiring' α] [CommSemiring' β] : CommSemiring' (α × β) where
instance [Ring' α] [Ring' β] : Ring' (α × β) where
instance [CommRing' α] [CommRing' β] : CommRing' (α × β) where

end Prod

section Pi

variable {ι β : Type}

instance [Add' β] : Add' (ι → β) := ⟨fun f g x => f x + g x⟩
instance [Mul' β] : Mul' (ι → β) := ⟨fun f g x => f x * g x⟩
instance [Zero' β] : Zero' (ι → β) := ⟨fun _ => 0⟩
instance [One' β] : One' (ι → β) := ⟨fun _ => 1⟩
instance [Neg' β] : Neg' (ι → β) := ⟨fun f x => -f x⟩
instance [AddSemigroup' β] : AddSemigroup' (ι → β) where
  add_assoc a b c := funext fun x => AddSemigroup'.add_assoc (a x) (b x) (c x)
instance [Semigroup' β] : Semigroup' (ι → β) where
  mul_assoc a b c := funext fun x => Semigroup'.mul_assoc (a x) (b x) (c x)
instance [AddCommSemigroup' β] : AddCommSemigroup' (ι → β) where
  add_comm a b := funext fun x => AddCommSemigroup'.add_comm (a x) (b x)
instance [CommSemigroup' β] : CommSemigroup' (ι → β) where
  mul_comm a b := funext fun x => CommSemigroup'.mul_comm (a x) (b x)
instance [AddMonoid' β] : AddMonoid' (ι → β) where
  zero_add a := funext fun x => AddMonoid'.zero_add (a x)
  add_zero a := funext fun x => AddMonoid'.add_zero (a x)
instance [Monoid' β] : Monoid' (ι → β) where
  one_mul a := funext fun x => Monoid'.one_mul (a x)
  mul_one a := funext fun x => Monoid'.mul_one (a x)
instance [AddCommMonoid' β] : AddCommMonoid' (ι → β) where
instance [CommMonoid' β] : CommMonoid' (ι → β) where
instance [AddGroup' β] : AddGroup' (ι → β) where
  neg_add_cancel a := funext fun x => AddGroup'.neg_add_cancel (a x)
instance [AddCommGroup' β] : AddCommGroup' (ι → β) where
instance [Distrib' β] : Distrib' (ι → β) where
  left_distrib a b c := funext fun x => Distrib'.left_distrib (a x) (b x) (c x)
  right_distrib a b c := funext fun x => Distrib'.right_distrib (a x) (b x) (c x)
instance [MulZeroClass' β] : MulZeroClass' (ι → β) where
  zero_mul a := funext fun x => MulZeroClass'.zero_mul (a x)
  mul_zero a := funext fun x => MulZeroClass'.mul_zero (a x)
instance [Semiring' β] : Semiring' (ι → β) where
instance [CommSemiring' β] : CommSemiring' (ι → β) where
instance [Ring' β] : Ring' (ι → β) where
instance [CommRing' β] : CommRing' (ι → β) where

end Pi

/-! Generic lemmas that mix parents of `CommRing'`. -/

section Lemmas

variable {α : Type} [CommRing' α]

theorem add_left_comm (a b c : α) : a + (b + c) = b + (a + c) := by
  rw [← AddSemigroup'.add_assoc, AddCommSemigroup'.add_comm a b, AddSemigroup'.add_assoc]

theorem mul_left_comm (a b c : α) : a * (b * c) = b * (a * c) := by
  rw [← Semigroup'.mul_assoc, CommSemigroup'.mul_comm a b, Semigroup'.mul_assoc]

theorem add_right_comm (a b c : α) : a + b + c = a + c + b := by
  rw [AddSemigroup'.add_assoc, AddCommSemigroup'.add_comm b c, ← AddSemigroup'.add_assoc]

theorem sq_add (a b : α) : (a + b) * (a + b) = a * a + (a * b + a * b) + b * b := by
  rw [Distrib'.left_distrib, Distrib'.right_distrib, Distrib'.right_distrib,
    CommSemigroup'.mul_comm b a, AddSemigroup'.add_assoc, ← AddSemigroup'.add_assoc (a * b),
    AddSemigroup'.add_assoc (a * a)]

theorem add_neg_cancel (a : α) : a + -a = 0 := by
  rw [AddCommSemigroup'.add_comm, AddGroup'.neg_add_cancel]

theorem neg_zero' : -(0 : α) = 0 := by
  rw [← AddMonoid'.add_zero (-0), AddGroup'.neg_add_cancel]

theorem add_left_cancel {a b c : α} (h : a + b = a + c) : b = c := by
  rw [← AddMonoid'.zero_add b, ← AddMonoid'.zero_add c, ← AddGroup'.neg_add_cancel a,
    AddSemigroup'.add_assoc, AddSemigroup'.add_assoc, h]

theorem mul_two_terms (a b c d : α) : (a + b) * (c + d) = a * c + a * d + (b * c + b * d) := by
  rw [Distrib'.right_distrib, Distrib'.left_distrib, Distrib'.left_distrib]

theorem expand3 (a b c : α) :
    (a + b + c) * (a + b + c) =
      (a + b) * (a + b) + (a + b) * c + (c * (a + b) + c * c) := by
  rw [mul_two_terms]

end Lemmas

/-! The generic lemmas at concrete, nested instances: each use unifies instances of
`Add'`/`Mul'`/`Zero'` obtained through different parents of the product and function
instances. -/

abbrev R1 := Int × Int
abbrev R2 := (Nat → Int) × Int
abbrev R3 := (Nat → Int × Int) × ((Bool → Int) × Int)
abbrev R4 := (Nat → (Bool → Int) × (Int × Int)) × (Unit → Int)

example (a b c : R1) : a + (b + c) = b + (a + c) := add_left_comm a b c
example (a b c : R2) : a + (b + c) = b + (a + c) := add_left_comm a b c
example (a b c : R3) : a + (b + c) = b + (a + c) := add_left_comm a b c
example (a b c : R4) : a + (b + c) = b + (a + c) := add_left_comm a b c
example (a b c : R1) : a * (b * c) = b * (a * c) := mul_left_comm a b c
example (a b c : R2) : a * (b * c) = b * (a * c) := mul_left_comm a b c
example (a b c : R3) : a * (b * c) = b * (a * c) := mul_left_comm a b c
example (a b c : R4) : a * (b * c) = b * (a * c) := mul_left_comm a b c
example (a b : R1) : (a + b) * (a + b) = a * a + (a * b + a * b) + b * b := sq_add a b
example (a b : R2) : (a + b) * (a + b) = a * a + (a * b + a * b) + b * b := sq_add a b
example (a b : R3) : (a + b) * (a + b) = a * a + (a * b + a * b) + b * b := sq_add a b
example (a b : R4) : (a + b) * (a + b) = a * a + (a * b + a * b) + b * b := sq_add a b
example (a : R3) : a + -a = 0 := add_neg_cancel a
example (a : R4) : a + -a = 0 := add_neg_cancel a
example : -(0 : R4) = 0 := neg_zero'
example (a b c : R3) (h : a + b = a + c) : b = c := add_left_cancel h
example (a b c : R4) (h : a + b = a + c) : b = c := add_left_cancel h
example (a b c d : R4) : (a + b) * (c + d) = a * c + a * d + (b * c + b * d) := mul_two_terms a b c d
example (a b c : R4) :
    (a + b + c) * (a + b + c) = (a + b) * (a + b) + (a + b) * c + (c * (a + b) + c * c) :=
  expand3 a b c

/-- The same lemmas proved again at the nested types by rewriting, which elaborates every
lemma application against the concrete instances. -/
example (a b c : R4) : a + b + c = c + (b + a) := by
  rw [AddCommSemigroup'.add_comm c, AddCommSemigroup'.add_comm b a, AddSemigroup'.add_assoc]
example (a b c : R3) : a * b * c = c * (b * a) := by
  rw [CommSemigroup'.mul_comm c, CommSemigroup'.mul_comm b a, Semigroup'.mul_assoc]
example (a b : R4) : (a + 0) * (b * 1) = a * b := by
  rw [AddMonoid'.add_zero, Monoid'.mul_one]
example (a b : R4) : 0 * a + b * 0 = 0 := by
  rw [MulZeroClass'.zero_mul, MulZeroClass'.mul_zero, AddMonoid'.add_zero]
example (a b c : R4) : a * (b + c) + 0 = a * c + a * b := by
  rw [AddMonoid'.add_zero, Distrib'.left_distrib, AddCommSemigroup'.add_comm]

/-! Larger types: the instance terms grow with the type, and so does the work of comparing
them. -/

abbrev R5 := R4 × (Nat → R3)
abbrev R6 := (Bool → R5) × (R4 × R2)
abbrev R7 := (Nat → R6) × (R5 × (Unit → R4))
abbrev R8 := (R7 × R6) × (Bool → R7)
abbrev R9 := (R8 × R7) × (Nat → R8)

/-- The same lemma applications and rewrites at type `T`. -/
macro "hier_bench " T:term : command => `(
  section
  example (a b c : $T) : a + (b + c) = b + (a + c) := add_left_comm a b c
  example (a b c : $T) : a * (b * c) = b * (a * c) := mul_left_comm a b c
  example (a b c : $T) : a + b + c = a + c + b := add_right_comm a b c
  example (a b : $T) : (a + b) * (a + b) = a * a + (a * b + a * b) + b * b := sq_add a b
  example (a : $T) : a + -a = 0 := add_neg_cancel a
  example : -(0 : $T) = 0 := neg_zero'
  example (a b c : $T) (h : a + b = a + c) : b = c := add_left_cancel h
  example (a b c d : $T) : (a + b) * (c + d) = a * c + a * d + (b * c + b * d) :=
    mul_two_terms a b c d
  example (a b c : $T) :
      (a + b + c) * (a + b + c) = (a + b) * (a + b) + (a + b) * c + (c * (a + b) + c * c) :=
    expand3 a b c
  example (a b c : $T) : a + b + c = c + (b + a) := by
    rw [AddCommSemigroup'.add_comm c, AddCommSemigroup'.add_comm b a, AddSemigroup'.add_assoc]
  example (a b c : $T) : a * b * c = c * (b * a) := by
    rw [CommSemigroup'.mul_comm c, CommSemigroup'.mul_comm b a, Semigroup'.mul_assoc]
  example (a b : $T) : (a + 0) * (b * 1) = a * b := by
    rw [AddMonoid'.add_zero, Monoid'.mul_one]
  example (a b : $T) : 0 * a + b * 0 = 0 := by
    rw [MulZeroClass'.zero_mul, MulZeroClass'.mul_zero, AddMonoid'.add_zero]
  example (a b c : $T) : a * (b + c) + 0 = a * c + a * b := by
    rw [AddMonoid'.add_zero, Distrib'.left_distrib, AddCommSemigroup'.add_comm]
  example : (inferInstance : Add' $T) = (AddCommGroup'.toAddGroup' : AddGroup' $T).toAdd' := rfl
  example : (inferInstance : Mul' $T) = (CommRing'.toCommSemiring' : CommSemiring' $T).toMul' :=
    rfl
  example : (inferInstance : Zero' $T) = (Ring'.toAddCommGroup' : AddCommGroup' $T).toZero' := rfl
  example : (Semiring'.toDistrib' : Distrib' $T).toAdd' = (inferInstance : AddMonoid' $T).toAdd' :=
    rfl
  end)

hier_bench R1
hier_bench R2
hier_bench R3
hier_bench R4
hier_bench R5
hier_bench R6
hier_bench R7
hier_bench R8
hier_bench R9

/-- Instances found along different paths of the hierarchy are definitionally equal. -/
example : (inferInstance : Add' R4) = (AddCommGroup'.toAddGroup' : AddGroup' R4).toAdd' := rfl
example : (inferInstance : Mul' R4) = (CommRing'.toCommSemiring' : CommSemiring' R4).toMul' := rfl
example : (inferInstance : Zero' R3) = (Ring'.toAddCommGroup' : AddCommGroup' R3).toZero' := rfl
example : (Semiring'.toDistrib' : Distrib' R4).toAdd' = (inferInstance : AddMonoid' R4).toAdd' :=
  rfl
example : (inferInstance : OrderedSemiring' Int).toLE' =
    (inferInstance : OrderedCommRing' Int).toPartialOrder'.toLE' := rfl

end Hier

namespace BigStruct

structure Config where
  f0 : Nat := 0
  f1 : Nat := 1
  f2 : Nat := 2
  f3 : Nat := 3
  f4 : Nat := 4
  f5 : Nat := 5
  f6 : Nat := 6
  f7 : Nat := 7
  f8 : Nat := 8
  f9 : Nat := 9
  g0 : String := "g0"
  g1 : String := "g1"
  g2 : String := "g2"
  g3 : String := "g3"
  g4 : String := "g4"
  g5 : String := "g5"
  g6 : String := "g6"
  g7 : String := "g7"
  g8 : String := "g8"
  g9 : String := "g9"
  h0 : Bool := true
  h1 : Bool := false
  h2 : Bool := true
  h3 : Bool := false
  h4 : Bool := true
  h5 : Bool := false
  h6 : Bool := true
  h7 : Bool := false
  h8 : Bool := true
  h9 : Bool := false

structure Config2 extends Config where
  i0 : Nat := f0 + f1
  i1 : Nat := f2 + f3
  i2 : Nat := f4 + f5
  i3 : Nat := f6 + f7
  i4 : Nat := f8 + f9
  j0 : List Nat := [i0, i1]
  j1 : List Nat := [i2, i3, i4]

structure Config3 extends Config2 where
  k0 : Nat := i0 + i1 + i2 + i3 + i4
  k1 : String := g0 ++ g1 ++ g2
  k2 : Bool := h0 && h1 || h2
  k3 : List Nat := j0 ++ j1
  k4 : Nat := k0 * 2
  k5 : Nat := k4 + f9
  k6 : String := k1 ++ g9
  k7 : Bool := k2 && h9
  k8 : List Nat := k3 ++ [k5]
  k9 : Nat := k8.length

def base : Config3 := {}

theorem base_k5 : base.k5 = 99 := rfl

theorem base_k9 : base.k9 = 6 := rfl

def update (c : Config3) (n : Nat) : Config3 :=
  { c with f0 := n, f5 := n + 1, g3 := "x", h7 := true, i2 := n, k4 := n * 3, k9 := 0 }

theorem update_f0 (c : Config3) (n : Nat) : (update c n).f0 = n := rfl

theorem update_keeps (c : Config3) (n : Nat) : (update c n).f1 = c.f1 ∧ (update c n).j1 = c.j1 ∧
    (update c n).k6 = c.k6 := ⟨rfl, rfl, rfl⟩

theorem eta (c : Config3) : { c with } = c := rfl

theorem eta2 (c : Config3) :
    ({ c.toConfig2 with
        k0 := c.k0
        k1 := c.k1
        k2 := c.k2
        k3 := c.k3
        k4 := c.k4
        k5 := c.k5
        k6 := c.k6
        k7 := c.k7
        k8 := c.k8
        k9 := c.k9 } : Config3) = c := rfl

theorem update_twice (c : Config3) (n m : Nat) : update (update c n) m = update c m := rfl

end BigStruct

namespace PostponedTC

/-!
Stresses postponed type-class resolution stuck on metavariables (`synthPending` / `synthesizeSyntheticMVars`
resumption loop, cf. lean4#14448 and lean4#16570): chained polymorphic literals and heterogeneous
operations whose default instances only resolve after earlier pending constraints progress.
-/

class MixAdd (α β : Type) (γ : outParam Type) where
  mix : α → β → γ

instance [Add α] : MixAdd α α α := ⟨(· + ·)⟩
instance : MixAdd Nat Int Int := ⟨fun n i => Int.ofNat n + i⟩
instance : MixAdd Int Nat Int := ⟨fun i n => i + Int.ofNat n⟩

def msum {α β γ : Type} [MixAdd α β γ] (a : α) (b : β) : γ := MixAdd.mix a b

/-- Chained polymorphic operations with numeric literals forcing postponed TC resumption rounds. -/
theorem postponed_chain_1 (x : Int) :
    msum (msum (msum (msum (msum (msum (msum (msum x (1 : Nat)) (2 : Nat)) (3 : Nat)) (4 : Nat)) (5 : Nat)) (6 : Nat)) (7 : Nat)) (8 : Nat) =
    x + 36 := by
  simp only [msum, MixAdd.mix]
  have h : ∀ n : Nat, Int.ofNat n = (n : Int) := fun _ => rfl
  simp only [h]
  omega

theorem postponed_chain_2 (x y : Int) :
    (msum (msum (msum (msum x (1 : Nat)) (2 : Nat)) (3 : Nat)) (4 : Nat)) +
    (msum (msum (msum (msum y (5 : Nat)) (6 : Nat)) (7 : Nat)) (8 : Nat)) +
    (msum (msum (msum (msum x (9 : Nat)) (10 : Nat)) (11 : Nat)) (12 : Nat)) +
    (msum (msum (msum (msum y (13 : Nat)) (14 : Nat)) (15 : Nat)) (16 : Nat)) =
    2 * x + 2 * y + 136 := by
  simp only [msum, MixAdd.mix]
  have h : ∀ n : Nat, Int.ofNat n = (n : Int) := fun _ => rfl
  simp only [h]
  omega

theorem postponed_diamond_prod (a b c : (Int × Int) × (Int × Int)) :
    a.1.1 + b.1.1 + c.1.1 + (0 + 1 + 2 + 3 + 4 + 5 + 6 + 7 + 8 + 9) =
    c.1.1 + b.1.1 + a.1.1 + 45 := by
  omega

end PostponedTC
