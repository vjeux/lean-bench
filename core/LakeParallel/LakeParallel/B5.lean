import LakeParallel.A10
import LakeParallel.A11

/-! Layer B module 5. -/

namespace LakeParallel.B5

def g (n : Nat) : Nat := A10.f n + A11.f n

theorem g_mono {a b : Nat} (h : a ≤ b) : g a ≤ g b := by
  have := A10.f_mono h
  have := A11.f_mono h
  unfold g; omega

theorem g_inj {a b : Nat} (h : g a = g b) : a = b := by
  unfold g A10.f A11.f at h; omega

theorem table_lengths (m : Nat) : (A10.table m).length + (A11.table m).length = 2 * m := by
  rw [A10.table_length, A11.table_length]; omega

def merged (m : Nat) : List Nat := A10.table m ++ A11.table m

theorem merged_length (m : Nat) : (merged m).length = 2 * m := by
  simp only [merged, List.length_append, A10.table_length, A11.table_length]; omega

theorem points (p : A10.Point) (q : A11.Point) (h : p.x = q.x) (h' : p.y = q.y) :
    p.norm + q.norm = (p.x * p.x) * 2 + (3 + 4) * p.y := by
  unfold A10.Point.norm A11.Point.norm
  rw [h, h']; omega

theorem total : (((shapes 3 30).map Shape.size).sum + ((shapes 4 30).map Shape.size).sum) =
    23585 := by decide

section Block0

theorem total_0 : ((shapes 5 38).map Shape.size).sum = 27344 := by decide

theorem sumTo_0 : sumTo 1530 = 1171215 := by decide +kernel

theorem fin_mul_0 : ∀ a b : Fin 16, a * b = b * a := by decide

theorem fin_add_0 : ∀ a b : Fin 14, a + b * 5 = b * 5 + a := by decide

theorem arith_0 (x y z : Nat) (h₁ : x + 5 * y ≤ z) (h₂ : z < 5 * 4 + 8) (h₃ : x ≥ 8) :
    y ≤ 3 := by
  omega

theorem lists_0 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 5)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_0 (n : Nat) : Nat := 5 * n + 8

theorem lin_inj_0 {a b : Nat} (h : lin_0 a + 0 = lin_0 b + 0) : a = b := by grind [lin_0]

theorem shape_0 (s : Shape) (h : s = .rect 5 38) : s.size = 190 := by subst h; rfl

end Block0

section Block1

theorem total_1 : ((shapes 7 32).map Shape.size).sum = 20624 := by decide

theorem sumTo_1 : sumTo 1711 = 1464616 := by decide +kernel

theorem fin_mul_1 : ∀ a b : Fin 22, a * b = b * a := by decide

theorem fin_add_1 : ∀ a b : Fin 14, a + b * 7 = b * 7 + a := by decide

theorem arith_1 (x y z : Nat) (h₁ : x + 7 * y ≤ z) (h₂ : z < 7 * 4 + 3) (h₃ : x ≥ 3) :
    y ≤ 3 := by
  omega

theorem lists_1 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 7)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_1 (n : Nat) : Nat := 7 * n + 3

theorem lin_inj_1 {a b : Nat} (h : lin_1 a + 1 = lin_1 b + 1) : a = b := by grind [lin_1]

theorem shape_1 (s : Shape) (h : s = .rect 7 32) : s.size = 224 := by subst h; rfl

end Block1

section Block2

theorem total_2 : ((shapes 6 46).map Shape.size).sum = 51018 := by decide

theorem sumTo_2 : sumTo 1104 = 609960 := by decide +kernel

theorem fin_mul_2 : ∀ a b : Fin 18, a * b = b * a := by decide

theorem fin_add_2 : ∀ a b : Fin 14, a + b * 6 = b * 6 + a := by decide

theorem arith_2 (x y z : Nat) (h₁ : x + 6 * y ≤ z) (h₂ : z < 6 * 4 + 10) (h₃ : x ≥ 10) :
    y ≤ 3 := by
  omega

theorem lists_2 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 6)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_2 (n : Nat) : Nat := 6 * n + 10

theorem lin_inj_2 {a b : Nat} (h : lin_2 a + 2 = lin_2 b + 2) : a = b := by grind [lin_2]

theorem shape_2 (s : Shape) (h : s = .rect 6 46) : s.size = 276 := by subst h; rfl

end Block2

section Block3

theorem total_3 : ((shapes 9 33).map Shape.size).sum = 24134 := by decide

theorem sumTo_3 : sumTo 1438 = 1034641 := by decide +kernel

theorem fin_mul_3 : ∀ a b : Fin 17, a * b = b * a := by decide

theorem fin_add_3 : ∀ a b : Fin 14, a + b * 9 = b * 9 + a := by decide

theorem arith_3 (x y z : Nat) (h₁ : x + 9 * y ≤ z) (h₂ : z < 9 * 4 + 6) (h₃ : x ≥ 6) :
    y ≤ 3 := by
  omega

theorem lists_3 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 9)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_3 (n : Nat) : Nat := 9 * n + 6

theorem lin_inj_3 {a b : Nat} (h : lin_3 a + 3 = lin_3 b + 3) : a = b := by grind [lin_3]

theorem shape_3 (s : Shape) (h : s = .rect 9 33) : s.size = 297 := by subst h; rfl

end Block3

section Block4

theorem total_4 : ((shapes 7 31).map Shape.size).sum = 20407 := by decide

theorem sumTo_4 : sumTo 1865 = 1740045 := by decide +kernel

theorem fin_mul_4 : ∀ a b : Fin 20, a * b = b * a := by decide

theorem fin_add_4 : ∀ a b : Fin 14, a + b * 7 = b * 7 + a := by decide

theorem arith_4 (x y z : Nat) (h₁ : x + 7 * y ≤ z) (h₂ : z < 7 * 4 + 1) (h₃ : x ≥ 1) :
    y ≤ 3 := by
  omega

theorem lists_4 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 7)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_4 (n : Nat) : Nat := 7 * n + 1

theorem lin_inj_4 {a b : Nat} (h : lin_4 a + 4 = lin_4 b + 4) : a = b := by grind [lin_4]

theorem shape_4 (s : Shape) (h : s = .rect 7 31) : s.size = 217 := by subst h; rfl

end Block4

section Block5

theorem total_5 : ((shapes 3 41).map Shape.size).sum = 28864 := by decide

theorem sumTo_5 : sumTo 1610 = 1296855 := by decide +kernel

theorem fin_mul_5 : ∀ a b : Fin 23, a * b = b * a := by decide

theorem fin_add_5 : ∀ a b : Fin 14, a + b * 3 = b * 3 + a := by decide

theorem arith_5 (x y z : Nat) (h₁ : x + 3 * y ≤ z) (h₂ : z < 3 * 4 + 11) (h₃ : x ≥ 11) :
    y ≤ 3 := by
  omega

theorem lists_5 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 3)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_5 (n : Nat) : Nat := 3 * n + 11

theorem lin_inj_5 {a b : Nat} (h : lin_5 a + 5 = lin_5 b + 5) : a = b := by grind [lin_5]

theorem shape_5 (s : Shape) (h : s = .rect 3 41) : s.size = 123 := by subst h; rfl

end Block5

section Block6

theorem total_6 : ((shapes 8 37).map Shape.size).sum = 33594 := by decide

theorem sumTo_6 : sumTo 1283 = 823686 := by decide +kernel

theorem fin_mul_6 : ∀ a b : Fin 16, a * b = b * a := by decide

theorem fin_add_6 : ∀ a b : Fin 14, a + b * 8 = b * 8 + a := by decide

theorem arith_6 (x y z : Nat) (h₁ : x + 8 * y ≤ z) (h₂ : z < 8 * 4 + 13) (h₃ : x ≥ 13) :
    y ≤ 3 := by
  omega

theorem lists_6 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 8)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_6 (n : Nat) : Nat := 8 * n + 13

theorem lin_inj_6 {a b : Nat} (h : lin_6 a + 6 = lin_6 b + 6) : a = b := by grind [lin_6]

theorem shape_6 (s : Shape) (h : s = .rect 8 37) : s.size = 296 := by subst h; rfl

end Block6

section Block7

theorem total_7 : ((shapes 10 46).map Shape.size).sum = 64170 := by decide

theorem sumTo_7 : sumTo 1259 = 793170 := by decide +kernel

theorem fin_mul_7 : ∀ a b : Fin 16, a * b = b * a := by decide

theorem fin_add_7 : ∀ a b : Fin 14, a + b * 10 = b * 10 + a := by decide

theorem arith_7 (x y z : Nat) (h₁ : x + 10 * y ≤ z) (h₂ : z < 10 * 4 + 11) (h₃ : x ≥ 11) :
    y ≤ 3 := by
  omega

theorem lists_7 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 10)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_7 (n : Nat) : Nat := 10 * n + 11

theorem lin_inj_7 {a b : Nat} (h : lin_7 a + 7 = lin_7 b + 7) : a = b := by grind [lin_7]

theorem shape_7 (s : Shape) (h : s = .rect 10 46) : s.size = 460 := by subst h; rfl

end Block7


end LakeParallel.B5
