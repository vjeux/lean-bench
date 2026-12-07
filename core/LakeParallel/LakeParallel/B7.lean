import LakeParallel.A14
import LakeParallel.A15

/-! Layer B module 7. -/

namespace LakeParallel.B7

def g (n : Nat) : Nat := A14.f n + A15.f n

theorem g_mono {a b : Nat} (h : a ≤ b) : g a ≤ g b := by
  have := A14.f_mono h
  have := A15.f_mono h
  unfold g; omega

theorem g_inj {a b : Nat} (h : g a = g b) : a = b := by
  unfold g A14.f A15.f at h; omega

theorem table_lengths (m : Nat) : (A14.table m).length + (A15.table m).length = 2 * m := by
  rw [A14.table_length, A15.table_length]; omega

def merged (m : Nat) : List Nat := A14.table m ++ A15.table m

theorem merged_length (m : Nat) : (merged m).length = 2 * m := by
  simp only [merged, List.length_append, A14.table_length, A15.table_length]; omega

theorem points (p : A14.Point) (q : A15.Point) (h : p.x = q.x) (h' : p.y = q.y) :
    p.norm + q.norm = (p.x * p.x) * 2 + (7 + 8) * p.y := by
  unfold A14.Point.norm A15.Point.norm
  rw [h, h']; omega

theorem total : (((shapes 7 30).map Shape.size).sum + ((shapes 8 30).map Shape.size).sum) =
    34025 := by decide

section Block0

theorem total_0 : ((shapes 3 41).map Shape.size).sum = 28864 := by decide

theorem sumTo_0 : sumTo 1810 = 1638955 := by decide +kernel

theorem fin_mul_0 : ∀ a b : Fin 20, a * b = b * a := by decide

theorem fin_add_0 : ∀ a b : Fin 14, a + b * 3 = b * 3 + a := by decide

theorem arith_0 (x y z : Nat) (h₁ : x + 3 * y ≤ z) (h₂ : z < 3 * 4 + 7) (h₃ : x ≥ 7) :
    y ≤ 3 := by
  omega

theorem lists_0 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 3)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_0 (n : Nat) : Nat := 3 * n + 7

theorem lin_inj_0 {a b : Nat} (h : lin_0 a + 0 = lin_0 b + 0) : a = b := by grind [lin_0]

theorem shape_0 (s : Shape) (h : s = .rect 3 41) : s.size = 123 := by subst h; rfl

end Block0

section Block1

theorem total_1 : ((shapes 8 36).map Shape.size).sum = 27786 := by decide

theorem sumTo_1 : sumTo 1207 = 729028 := by decide +kernel

theorem fin_mul_1 : ∀ a b : Fin 16, a * b = b * a := by decide

theorem fin_add_1 : ∀ a b : Fin 14, a + b * 8 = b * 8 + a := by decide

theorem arith_1 (x y z : Nat) (h₁ : x + 8 * y ≤ z) (h₂ : z < 8 * 4 + 13) (h₃ : x ≥ 13) :
    y ≤ 3 := by
  omega

theorem lists_1 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 8)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_1 (n : Nat) : Nat := 8 * n + 13

theorem lin_inj_1 {a b : Nat} (h : lin_1 a + 1 = lin_1 b + 1) : a = b := by grind [lin_1]

theorem shape_1 (s : Shape) (h : s = .rect 8 36) : s.size = 288 := by subst h; rfl

end Block1

section Block2

theorem total_2 : ((shapes 2 47).map Shape.size).sum = 39494 := by decide

theorem sumTo_2 : sumTo 1105 = 611065 := by decide +kernel

theorem fin_mul_2 : ∀ a b : Fin 20, a * b = b * a := by decide

theorem fin_add_2 : ∀ a b : Fin 14, a + b * 2 = b * 2 + a := by decide

theorem arith_2 (x y z : Nat) (h₁ : x + 2 * y ≤ z) (h₂ : z < 2 * 4 + 12) (h₃ : x ≥ 12) :
    y ≤ 3 := by
  omega

theorem lists_2 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 2)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_2 (n : Nat) : Nat := 2 * n + 12

theorem lin_inj_2 {a b : Nat} (h : lin_2 a + 2 = lin_2 b + 2) : a = b := by grind [lin_2]

theorem shape_2 (s : Shape) (h : s = .rect 2 47) : s.size = 94 := by subst h; rfl

end Block2

section Block3

theorem total_3 : ((shapes 3 31).map Shape.size).sum = 14467 := by decide

theorem sumTo_3 : sumTo 1160 = 673380 := by decide +kernel

theorem fin_mul_3 : ∀ a b : Fin 22, a * b = b * a := by decide

theorem fin_add_3 : ∀ a b : Fin 14, a + b * 3 = b * 3 + a := by decide

theorem arith_3 (x y z : Nat) (h₁ : x + 3 * y ≤ z) (h₂ : z < 3 * 4 + 3) (h₃ : x ≥ 3) :
    y ≤ 3 := by
  omega

theorem lists_3 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 3)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_3 (n : Nat) : Nat := 3 * n + 3

theorem lin_inj_3 {a b : Nat} (h : lin_3 a + 3 = lin_3 b + 3) : a = b := by grind [lin_3]

theorem shape_3 (s : Shape) (h : s = .rect 3 31) : s.size = 93 := by subst h; rfl

end Block3

section Block4

theorem total_4 : ((shapes 3 38).map Shape.size).sum = 23370 := by decide

theorem sumTo_4 : sumTo 1166 = 680361 := by decide +kernel

theorem fin_mul_4 : ∀ a b : Fin 19, a * b = b * a := by decide

theorem fin_add_4 : ∀ a b : Fin 14, a + b * 3 = b * 3 + a := by decide

theorem arith_4 (x y z : Nat) (h₁ : x + 3 * y ≤ z) (h₂ : z < 3 * 4 + 2) (h₃ : x ≥ 2) :
    y ≤ 3 := by
  omega

theorem lists_4 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 3)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_4 (n : Nat) : Nat := 3 * n + 2

theorem lin_inj_4 {a b : Nat} (h : lin_4 a + 4 = lin_4 b + 4) : a = b := by grind [lin_4]

theorem shape_4 (s : Shape) (h : s = .rect 3 38) : s.size = 114 := by subst h; rfl

end Block4

section Block5

theorem total_5 : ((shapes 9 42).map Shape.size).sum = 43694 := by decide

theorem sumTo_5 : sumTo 1298 = 843051 := by decide +kernel

theorem fin_mul_5 : ∀ a b : Fin 23, a * b = b * a := by decide

theorem fin_add_5 : ∀ a b : Fin 14, a + b * 9 = b * 9 + a := by decide

theorem arith_5 (x y z : Nat) (h₁ : x + 9 * y ≤ z) (h₂ : z < 9 * 4 + 4) (h₃ : x ≥ 4) :
    y ≤ 3 := by
  omega

theorem lists_5 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 9)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_5 (n : Nat) : Nat := 9 * n + 4

theorem lin_inj_5 {a b : Nat} (h : lin_5 a + 5 = lin_5 b + 5) : a = b := by grind [lin_5]

theorem shape_5 (s : Shape) (h : s = .rect 9 42) : s.size = 378 := by subst h; rfl

end Block5

section Block6

theorem total_6 : ((shapes 10 39).map Shape.size).sum = 38740 := by decide

theorem sumTo_6 : sumTo 1515 = 1148370 := by decide +kernel

theorem fin_mul_6 : ∀ a b : Fin 20, a * b = b * a := by decide

theorem fin_add_6 : ∀ a b : Fin 14, a + b * 10 = b * 10 + a := by decide

theorem arith_6 (x y z : Nat) (h₁ : x + 10 * y ≤ z) (h₂ : z < 10 * 4 + 7) (h₃ : x ≥ 7) :
    y ≤ 3 := by
  omega

theorem lists_6 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 10)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_6 (n : Nat) : Nat := 10 * n + 7

theorem lin_inj_6 {a b : Nat} (h : lin_6 a + 6 = lin_6 b + 6) : a = b := by grind [lin_6]

theorem shape_6 (s : Shape) (h : s = .rect 10 39) : s.size = 390 := by subst h; rfl

end Block6

section Block7

theorem total_7 : ((shapes 4 31).map Shape.size).sum = 15853 := by decide

theorem sumTo_7 : sumTo 1127 = 635628 := by decide +kernel

theorem fin_mul_7 : ∀ a b : Fin 20, a * b = b * a := by decide

theorem fin_add_7 : ∀ a b : Fin 14, a + b * 4 = b * 4 + a := by decide

theorem arith_7 (x y z : Nat) (h₁ : x + 4 * y ≤ z) (h₂ : z < 4 * 4 + 8) (h₃ : x ≥ 8) :
    y ≤ 3 := by
  omega

theorem lists_7 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 4)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_7 (n : Nat) : Nat := 4 * n + 8

theorem lin_inj_7 {a b : Nat} (h : lin_7 a + 7 = lin_7 b + 7) : a = b := by grind [lin_7]

theorem shape_7 (s : Shape) (h : s = .rect 4 31) : s.size = 124 := by subst h; rfl

end Block7


end LakeParallel.B7
