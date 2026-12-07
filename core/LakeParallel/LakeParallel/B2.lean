import LakeParallel.A4
import LakeParallel.A5

/-! Layer B module 2. -/

namespace LakeParallel.B2

def g (n : Nat) : Nat := A4.f n + A5.f n

theorem g_mono {a b : Nat} (h : a ≤ b) : g a ≤ g b := by
  have := A4.f_mono h
  have := A5.f_mono h
  unfold g; omega

theorem g_inj {a b : Nat} (h : g a = g b) : a = b := by
  unfold g A4.f A5.f at h; omega

theorem table_lengths (m : Nat) : (A4.table m).length + (A5.table m).length = 2 * m := by
  rw [A4.table_length, A5.table_length]; omega

def merged (m : Nat) : List Nat := A4.table m ++ A5.table m

theorem merged_length (m : Nat) : (merged m).length = 2 * m := by
  simp only [merged, List.length_append, A4.table_length, A5.table_length]; omega

theorem points (p : A4.Point) (q : A5.Point) (h : p.x = q.x) (h' : p.y = q.y) :
    p.norm + q.norm = (p.x * p.x) * 2 + (6 + 7) * p.y := by
  unfold A4.Point.norm A5.Point.norm
  rw [h, h']; omega

theorem total : (((shapes 6 30).map Shape.size).sum + ((shapes 7 30).map Shape.size).sum) =
    31235 := by decide

section Block0

theorem total_0 : ((shapes 7 31).map Shape.size).sum = 20407 := by decide

theorem sumTo_0 : sumTo 1850 = 1712175 := by decide +kernel

theorem fin_mul_0 : ∀ a b : Fin 16, a * b = b * a := by decide

theorem fin_add_0 : ∀ a b : Fin 14, a + b * 7 = b * 7 + a := by decide

theorem arith_0 (x y z : Nat) (h₁ : x + 7 * y ≤ z) (h₂ : z < 7 * 4 + 9) (h₃ : x ≥ 9) :
    y ≤ 3 := by
  omega

theorem lists_0 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 7)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_0 (n : Nat) : Nat := 7 * n + 9

theorem lin_inj_0 {a b : Nat} (h : lin_0 a + 0 = lin_0 b + 0) : a = b := by grind [lin_0]

theorem shape_0 (s : Shape) (h : s = .rect 7 31) : s.size = 217 := by subst h; rfl

end Block0

section Block1

theorem total_1 : ((shapes 5 36).map Shape.size).sum = 22116 := by decide

theorem sumTo_1 : sumTo 1913 = 1830741 := by decide +kernel

theorem fin_mul_1 : ∀ a b : Fin 20, a * b = b * a := by decide

theorem fin_add_1 : ∀ a b : Fin 14, a + b * 5 = b * 5 + a := by decide

theorem arith_1 (x y z : Nat) (h₁ : x + 5 * y ≤ z) (h₂ : z < 5 * 4 + 5) (h₃ : x ≥ 5) :
    y ≤ 3 := by
  omega

theorem lists_1 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 5)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_1 (n : Nat) : Nat := 5 * n + 5

theorem lin_inj_1 {a b : Nat} (h : lin_1 a + 1 = lin_1 b + 1) : a = b := by grind [lin_1]

theorem shape_1 (s : Shape) (h : s = .rect 5 36) : s.size = 180 := by subst h; rfl

end Block1

section Block2

theorem total_2 : ((shapes 4 31).map Shape.size).sum = 15853 := by decide

theorem sumTo_2 : sumTo 1451 = 1053426 := by decide +kernel

theorem fin_mul_2 : ∀ a b : Fin 18, a * b = b * a := by decide

theorem fin_add_2 : ∀ a b : Fin 14, a + b * 4 = b * 4 + a := by decide

theorem arith_2 (x y z : Nat) (h₁ : x + 4 * y ≤ z) (h₂ : z < 4 * 4 + 13) (h₃ : x ≥ 13) :
    y ≤ 3 := by
  omega

theorem lists_2 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 4)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_2 (n : Nat) : Nat := 4 * n + 13

theorem lin_inj_2 {a b : Nat} (h : lin_2 a + 2 = lin_2 b + 2) : a = b := by grind [lin_2]

theorem shape_2 (s : Shape) (h : s = .rect 4 31) : s.size = 124 := by subst h; rfl

end Block2

section Block3

theorem total_3 : ((shapes 7 49).map Shape.size).sum = 63667 := by decide

theorem sumTo_3 : sumTo 1661 = 1380291 := by decide +kernel

theorem fin_mul_3 : ∀ a b : Fin 20, a * b = b * a := by decide

theorem fin_add_3 : ∀ a b : Fin 14, a + b * 7 = b * 7 + a := by decide

theorem arith_3 (x y z : Nat) (h₁ : x + 7 * y ≤ z) (h₂ : z < 7 * 4 + 2) (h₃ : x ≥ 2) :
    y ≤ 3 := by
  omega

theorem lists_3 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 7)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_3 (n : Nat) : Nat := 7 * n + 2

theorem lin_inj_3 {a b : Nat} (h : lin_3 a + 3 = lin_3 b + 3) : a = b := by grind [lin_3]

theorem shape_3 (s : Shape) (h : s = .rect 7 49) : s.size = 343 := by subst h; rfl

end Block3

section Block4

theorem total_4 : ((shapes 10 44).map Shape.size).sum = 54987 := by decide

theorem sumTo_4 : sumTo 1439 = 1036080 := by decide +kernel

theorem fin_mul_4 : ∀ a b : Fin 16, a * b = b * a := by decide

theorem fin_add_4 : ∀ a b : Fin 14, a + b * 10 = b * 10 + a := by decide

theorem arith_4 (x y z : Nat) (h₁ : x + 10 * y ≤ z) (h₂ : z < 10 * 4 + 3) (h₃ : x ≥ 3) :
    y ≤ 3 := by
  omega

theorem lists_4 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 10)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_4 (n : Nat) : Nat := 10 * n + 3

theorem lin_inj_4 {a b : Nat} (h : lin_4 a + 4 = lin_4 b + 4) : a = b := by grind [lin_4]

theorem shape_4 (s : Shape) (h : s = .rect 10 44) : s.size = 440 := by subst h; rfl

end Block4

section Block5

theorem total_5 : ((shapes 10 35).map Shape.size).sum = 31836 := by decide

theorem sumTo_5 : sumTo 1256 = 789396 := by decide +kernel

theorem fin_mul_5 : ∀ a b : Fin 22, a * b = b * a := by decide

theorem fin_add_5 : ∀ a b : Fin 14, a + b * 10 = b * 10 + a := by decide

theorem arith_5 (x y z : Nat) (h₁ : x + 10 * y ≤ z) (h₂ : z < 10 * 4 + 12) (h₃ : x ≥ 12) :
    y ≤ 3 := by
  omega

theorem lists_5 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 10)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_5 (n : Nat) : Nat := 10 * n + 12

theorem lin_inj_5 {a b : Nat} (h : lin_5 a + 5 = lin_5 b + 5) : a = b := by grind [lin_5]

theorem shape_5 (s : Shape) (h : s = .rect 10 35) : s.size = 350 := by subst h; rfl

end Block5

section Block6

theorem total_6 : ((shapes 5 34).map Shape.size).sum = 21866 := by decide

theorem sumTo_6 : sumTo 1723 = 1485226 := by decide +kernel

theorem fin_mul_6 : ∀ a b : Fin 18, a * b = b * a := by decide

theorem fin_add_6 : ∀ a b : Fin 14, a + b * 5 = b * 5 + a := by decide

theorem arith_6 (x y z : Nat) (h₁ : x + 5 * y ≤ z) (h₂ : z < 5 * 4 + 8) (h₃ : x ≥ 8) :
    y ≤ 3 := by
  omega

theorem lists_6 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 5)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_6 (n : Nat) : Nat := 5 * n + 8

theorem lin_inj_6 {a b : Nat} (h : lin_6 a + 6 = lin_6 b + 6) : a = b := by grind [lin_6]

theorem shape_6 (s : Shape) (h : s = .rect 5 34) : s.size = 170 := by subst h; rfl

end Block6

section Block7

theorem total_7 : ((shapes 3 45).map Shape.size).sum = 35250 := by decide

theorem sumTo_7 : sumTo 1277 = 816003 := by decide +kernel

theorem fin_mul_7 : ∀ a b : Fin 20, a * b = b * a := by decide

theorem fin_add_7 : ∀ a b : Fin 14, a + b * 3 = b * 3 + a := by decide

theorem arith_7 (x y z : Nat) (h₁ : x + 3 * y ≤ z) (h₂ : z < 3 * 4 + 11) (h₃ : x ≥ 11) :
    y ≤ 3 := by
  omega

theorem lists_7 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 3)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_7 (n : Nat) : Nat := 3 * n + 11

theorem lin_inj_7 {a b : Nat} (h : lin_7 a + 7 = lin_7 b + 7) : a = b := by grind [lin_7]

theorem shape_7 (s : Shape) (h : s = .rect 3 45) : s.size = 135 := by subst h; rfl

end Block7


end LakeParallel.B2
