import LakeParallel.B3
import LakeParallel.B4
import LakeParallel.B5

/-! Layer C module 1. -/

namespace LakeParallel.C1

def h (n : Nat) : Nat := B3.g n + B4.g n + B5.g n

theorem h_mono {a b : Nat} (hab : a ≤ b) : h a ≤ h b := by
  have := B3.g_mono hab
  have := B4.g_mono hab
  have := B5.g_mono hab
  unfold h; omega

theorem merged_lengths (m : Nat) :
    (B3.merged m).length + (B4.merged m).length + (B5.merged m).length = 6 * m := by
  rw [B3.merged_length, B4.merged_length, B5.merged_length]; omega

theorem h_ge (n : Nat) : 6 * n ≤ h n := by
  simp only [h, B3.g, B4.g, B5.g, A6.f, A7.f, A8.f, A9.f, A10.f, A11.f]; omega

section Block0

theorem total_0 : ((shapes 5 36).map Shape.size).sum = 22116 := by decide

theorem sumTo_0 : sumTo 1063 = 565516 := by decide +kernel

theorem fin_mul_0 : ∀ a b : Fin 16, a * b = b * a := by decide

theorem fin_add_0 : ∀ a b : Fin 14, a + b * 5 = b * 5 + a := by decide

theorem arith_0 (x y z : Nat) (h₁ : x + 5 * y ≤ z) (h₂ : z < 5 * 4 + 3) (h₃ : x ≥ 3) :
    y ≤ 3 := by
  omega

theorem lists_0 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 5)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_0 (n : Nat) : Nat := 5 * n + 3

theorem lin_inj_0 {a b : Nat} (h : lin_0 a + 0 = lin_0 b + 0) : a = b := by grind [lin_0]

theorem shape_0 (s : Shape) (h : s = .rect 5 36) : s.size = 180 := by subst h; rfl

end Block0

section Block1

theorem total_1 : ((shapes 8 37).map Shape.size).sum = 33594 := by decide

theorem sumTo_1 : sumTo 1511 = 1142316 := by decide +kernel

theorem fin_mul_1 : ∀ a b : Fin 19, a * b = b * a := by decide

theorem fin_add_1 : ∀ a b : Fin 14, a + b * 8 = b * 8 + a := by decide

theorem arith_1 (x y z : Nat) (h₁ : x + 8 * y ≤ z) (h₂ : z < 8 * 4 + 10) (h₃ : x ≥ 10) :
    y ≤ 3 := by
  omega

theorem lists_1 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 8)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_1 (n : Nat) : Nat := 8 * n + 10

theorem lin_inj_1 {a b : Nat} (h : lin_1 a + 1 = lin_1 b + 1) : a = b := by grind [lin_1]

theorem shape_1 (s : Shape) (h : s = .rect 8 37) : s.size = 296 := by subst h; rfl

end Block1

section Block2

theorem total_2 : ((shapes 6 45).map Shape.size).sum = 43215 := by decide

theorem sumTo_2 : sumTo 1157 = 669903 := by decide +kernel

theorem fin_mul_2 : ∀ a b : Fin 22, a * b = b * a := by decide

theorem fin_add_2 : ∀ a b : Fin 14, a + b * 6 = b * 6 + a := by decide

theorem arith_2 (x y z : Nat) (h₁ : x + 6 * y ≤ z) (h₂ : z < 6 * 4 + 11) (h₃ : x ≥ 11) :
    y ≤ 3 := by
  omega

theorem lists_2 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 6)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_2 (n : Nat) : Nat := 6 * n + 11

theorem lin_inj_2 {a b : Nat} (h : lin_2 a + 2 = lin_2 b + 2) : a = b := by grind [lin_2]

theorem shape_2 (s : Shape) (h : s = .rect 6 45) : s.size = 270 := by subst h; rfl

end Block2

section Block3

theorem total_3 : ((shapes 5 48).map Shape.size).sum = 48304 := by decide

theorem sumTo_3 : sumTo 1235 = 763230 := by decide +kernel

theorem fin_mul_3 : ∀ a b : Fin 19, a * b = b * a := by decide

theorem fin_add_3 : ∀ a b : Fin 14, a + b * 5 = b * 5 + a := by decide

theorem arith_3 (x y z : Nat) (h₁ : x + 5 * y ≤ z) (h₂ : z < 5 * 4 + 11) (h₃ : x ≥ 11) :
    y ≤ 3 := by
  omega

theorem lists_3 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 5)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_3 (n : Nat) : Nat := 5 * n + 11

theorem lin_inj_3 {a b : Nat} (h : lin_3 a + 3 = lin_3 b + 3) : a = b := by grind [lin_3]

theorem shape_3 (s : Shape) (h : s = .rect 5 48) : s.size = 240 := by subst h; rfl

end Block3

section Block4

theorem total_4 : ((shapes 3 30).map Shape.size).sum = 11200 := by decide

theorem sumTo_4 : sumTo 1562 = 1220703 := by decide +kernel

theorem fin_mul_4 : ∀ a b : Fin 16, a * b = b * a := by decide

theorem fin_add_4 : ∀ a b : Fin 14, a + b * 3 = b * 3 + a := by decide

theorem arith_4 (x y z : Nat) (h₁ : x + 3 * y ≤ z) (h₂ : z < 3 * 4 + 10) (h₃ : x ≥ 10) :
    y ≤ 3 := by
  omega

theorem lists_4 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 3)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_4 (n : Nat) : Nat := 3 * n + 10

theorem lin_inj_4 {a b : Nat} (h : lin_4 a + 4 = lin_4 b + 4) : a = b := by grind [lin_4]

theorem shape_4 (s : Shape) (h : s = .rect 3 30) : s.size = 90 := by subst h; rfl

end Block4

section Block5

theorem total_5 : ((shapes 6 40).map Shape.size).sum = 35611 := by decide

theorem sumTo_5 : sumTo 1138 = 648091 := by decide +kernel

theorem fin_mul_5 : ∀ a b : Fin 18, a * b = b * a := by decide

theorem fin_add_5 : ∀ a b : Fin 14, a + b * 6 = b * 6 + a := by decide

theorem arith_5 (x y z : Nat) (h₁ : x + 6 * y ≤ z) (h₂ : z < 6 * 4 + 10) (h₃ : x ≥ 10) :
    y ≤ 3 := by
  omega

theorem lists_5 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 6)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_5 (n : Nat) : Nat := 6 * n + 10

theorem lin_inj_5 {a b : Nat} (h : lin_5 a + 5 = lin_5 b + 5) : a = b := by grind [lin_5]

theorem shape_5 (s : Shape) (h : s = .rect 6 40) : s.size = 240 := by subst h; rfl

end Block5

section Block6

theorem total_6 : ((shapes 2 40).map Shape.size).sum = 26623 := by decide

theorem sumTo_6 : sumTo 1396 = 975106 := by decide +kernel

theorem fin_mul_6 : ∀ a b : Fin 21, a * b = b * a := by decide

theorem fin_add_6 : ∀ a b : Fin 14, a + b * 2 = b * 2 + a := by decide

theorem arith_6 (x y z : Nat) (h₁ : x + 2 * y ≤ z) (h₂ : z < 2 * 4 + 2) (h₃ : x ≥ 2) :
    y ≤ 3 := by
  omega

theorem lists_6 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 2)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_6 (n : Nat) : Nat := 2 * n + 2

theorem lin_inj_6 {a b : Nat} (h : lin_6 a + 6 = lin_6 b + 6) : a = b := by grind [lin_6]

theorem shape_6 (s : Shape) (h : s = .rect 2 40) : s.size = 80 := by subst h; rfl

end Block6

section Block7

theorem total_7 : ((shapes 4 49).map Shape.size).sum = 53416 := by decide

theorem sumTo_7 : sumTo 1298 = 843051 := by decide +kernel

theorem fin_mul_7 : ∀ a b : Fin 20, a * b = b * a := by decide

theorem fin_add_7 : ∀ a b : Fin 14, a + b * 4 = b * 4 + a := by decide

theorem arith_7 (x y z : Nat) (h₁ : x + 4 * y ≤ z) (h₂ : z < 4 * 4 + 5) (h₃ : x ≥ 5) :
    y ≤ 3 := by
  omega

theorem lists_7 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 4)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_7 (n : Nat) : Nat := 4 * n + 5

theorem lin_inj_7 {a b : Nat} (h : lin_7 a + 7 = lin_7 b + 7) : a = b := by grind [lin_7]

theorem shape_7 (s : Shape) (h : s = .rect 4 49) : s.size = 196 := by subst h; rfl

end Block7


end LakeParallel.C1
