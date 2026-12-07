import LakeParallel.A12
import LakeParallel.A13

/-! Layer B module 6. -/

namespace LakeParallel.B6

def g (n : Nat) : Nat := A12.f n + A13.f n

theorem g_mono {a b : Nat} (h : a ≤ b) : g a ≤ g b := by
  have := A12.f_mono h
  have := A13.f_mono h
  unfold g; omega

theorem g_inj {a b : Nat} (h : g a = g b) : a = b := by
  unfold g A12.f A13.f at h; omega

theorem table_lengths (m : Nat) : (A12.table m).length + (A13.table m).length = 2 * m := by
  rw [A12.table_length, A13.table_length]; omega

def merged (m : Nat) : List Nat := A12.table m ++ A13.table m

theorem merged_length (m : Nat) : (merged m).length = 2 * m := by
  simp only [merged, List.length_append, A12.table_length, A13.table_length]; omega

theorem points (p : A12.Point) (q : A13.Point) (h : p.x = q.x) (h' : p.y = q.y) :
    p.norm + q.norm = (p.x * p.x) * 2 + (5 + 6) * p.y := by
  unfold A12.Point.norm A13.Point.norm
  rw [h, h']; omega

theorem total : (((shapes 5 30).map Shape.size).sum + ((shapes 6 30).map Shape.size).sum) =
    28565 := by decide

section Block0

theorem total_0 : ((shapes 2 46).map Shape.size).sum = 39402 := by decide

theorem sumTo_0 : sumTo 1941 = 1884711 := by decide +kernel

theorem fin_mul_0 : ∀ a b : Fin 17, a * b = b * a := by decide

theorem fin_add_0 : ∀ a b : Fin 14, a + b * 2 = b * 2 + a := by decide

theorem arith_0 (x y z : Nat) (h₁ : x + 2 * y ≤ z) (h₂ : z < 2 * 4 + 13) (h₃ : x ≥ 13) :
    y ≤ 3 := by
  omega

theorem lists_0 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 2)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_0 (n : Nat) : Nat := 2 * n + 13

theorem lin_inj_0 {a b : Nat} (h : lin_0 a + 0 = lin_0 b + 0) : a = b := by grind [lin_0]

theorem shape_0 (s : Shape) (h : s = .rect 2 46) : s.size = 92 := by subst h; rfl

end Block0

section Block1

theorem total_1 : ((shapes 5 32).map Shape.size).sum = 17460 := by decide

theorem sumTo_1 : sumTo 1878 = 1764381 := by decide +kernel

theorem fin_mul_1 : ∀ a b : Fin 20, a * b = b * a := by decide

theorem fin_add_1 : ∀ a b : Fin 14, a + b * 5 = b * 5 + a := by decide

theorem arith_1 (x y z : Nat) (h₁ : x + 5 * y ≤ z) (h₂ : z < 5 * 4 + 9) (h₃ : x ≥ 9) :
    y ≤ 3 := by
  omega

theorem lists_1 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 5)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_1 (n : Nat) : Nat := 5 * n + 9

theorem lin_inj_1 {a b : Nat} (h : lin_1 a + 1 = lin_1 b + 1) : a = b := by grind [lin_1]

theorem shape_1 (s : Shape) (h : s = .rect 5 32) : s.size = 160 := by subst h; rfl

end Block1

section Block2

theorem total_2 : ((shapes 8 34).map Shape.size).sum = 27428 := by decide

theorem sumTo_2 : sumTo 1474 = 1087075 := by decide +kernel

theorem fin_mul_2 : ∀ a b : Fin 22, a * b = b * a := by decide

theorem fin_add_2 : ∀ a b : Fin 14, a + b * 8 = b * 8 + a := by decide

theorem arith_2 (x y z : Nat) (h₁ : x + 8 * y ≤ z) (h₂ : z < 8 * 4 + 3) (h₃ : x ≥ 3) :
    y ≤ 3 := by
  omega

theorem lists_2 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 8)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_2 (n : Nat) : Nat := 8 * n + 3

theorem lin_inj_2 {a b : Nat} (h : lin_2 a + 2 = lin_2 b + 2) : a = b := by grind [lin_2]

theorem shape_2 (s : Shape) (h : s = .rect 8 34) : s.size = 272 := by subst h; rfl

end Block2

section Block3

theorem total_3 : ((shapes 5 46).map Shape.size).sum = 47970 := by decide

theorem sumTo_3 : sumTo 1104 = 609960 := by decide +kernel

theorem fin_mul_3 : ∀ a b : Fin 23, a * b = b * a := by decide

theorem fin_add_3 : ∀ a b : Fin 14, a + b * 5 = b * 5 + a := by decide

theorem arith_3 (x y z : Nat) (h₁ : x + 5 * y ≤ z) (h₂ : z < 5 * 4 + 2) (h₃ : x ≥ 2) :
    y ≤ 3 := by
  omega

theorem lists_3 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 5)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_3 (n : Nat) : Nat := 5 * n + 2

theorem lin_inj_3 {a b : Nat} (h : lin_3 a + 3 = lin_3 b + 3) : a = b := by grind [lin_3]

theorem shape_3 (s : Shape) (h : s = .rect 5 46) : s.size = 230 := by subst h; rfl

end Block3

section Block4

theorem total_4 : ((shapes 2 43).map Shape.size).sum = 32597 := by decide

theorem sumTo_4 : sumTo 1506 = 1134771 := by decide +kernel

theorem fin_mul_4 : ∀ a b : Fin 20, a * b = b * a := by decide

theorem fin_add_4 : ∀ a b : Fin 14, a + b * 2 = b * 2 + a := by decide

theorem arith_4 (x y z : Nat) (h₁ : x + 2 * y ≤ z) (h₂ : z < 2 * 4 + 8) (h₃ : x ≥ 8) :
    y ≤ 3 := by
  omega

theorem lists_4 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 2)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_4 (n : Nat) : Nat := 2 * n + 8

theorem lin_inj_4 {a b : Nat} (h : lin_4 a + 4 = lin_4 b + 4) : a = b := by grind [lin_4]

theorem shape_4 (s : Shape) (h : s = .rect 2 43) : s.size = 86 := by subst h; rfl

end Block4

section Block5

theorem total_5 : ((shapes 4 32).map Shape.size).sum = 15977 := by decide

theorem sumTo_5 : sumTo 1080 = 583740 := by decide +kernel

theorem fin_mul_5 : ∀ a b : Fin 20, a * b = b * a := by decide

theorem fin_add_5 : ∀ a b : Fin 14, a + b * 4 = b * 4 + a := by decide

theorem arith_5 (x y z : Nat) (h₁ : x + 4 * y ≤ z) (h₂ : z < 4 * 4 + 10) (h₃ : x ≥ 10) :
    y ≤ 3 := by
  omega

theorem lists_5 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 4)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_5 (n : Nat) : Nat := 4 * n + 10

theorem lin_inj_5 {a b : Nat} (h : lin_5 a + 5 = lin_5 b + 5) : a = b := by grind [lin_5]

theorem shape_5 (s : Shape) (h : s = .rect 4 32) : s.size = 128 := by subst h; rfl

end Block5

section Block6

theorem total_6 : ((shapes 8 41).map Shape.size).sum = 40929 := by decide

theorem sumTo_6 : sumTo 1751 = 1533876 := by decide +kernel

theorem fin_mul_6 : ∀ a b : Fin 22, a * b = b * a := by decide

theorem fin_add_6 : ∀ a b : Fin 14, a + b * 8 = b * 8 + a := by decide

theorem arith_6 (x y z : Nat) (h₁ : x + 8 * y ≤ z) (h₂ : z < 8 * 4 + 8) (h₃ : x ≥ 8) :
    y ≤ 3 := by
  omega

theorem lists_6 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 8)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_6 (n : Nat) : Nat := 8 * n + 8

theorem lin_inj_6 {a b : Nat} (h : lin_6 a + 6 = lin_6 b + 6) : a = b := by grind [lin_6]

theorem shape_6 (s : Shape) (h : s = .rect 8 41) : s.size = 328 := by subst h; rfl

end Block6

section Block7

theorem total_7 : ((shapes 9 34).map Shape.size).sum = 29426 := by decide

theorem sumTo_7 : sumTo 1334 = 890445 := by decide +kernel

theorem fin_mul_7 : ∀ a b : Fin 22, a * b = b * a := by decide

theorem fin_add_7 : ∀ a b : Fin 14, a + b * 9 = b * 9 + a := by decide

theorem arith_7 (x y z : Nat) (h₁ : x + 9 * y ≤ z) (h₂ : z < 9 * 4 + 12) (h₃ : x ≥ 12) :
    y ≤ 3 := by
  omega

theorem lists_7 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 9)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_7 (n : Nat) : Nat := 9 * n + 12

theorem lin_inj_7 {a b : Nat} (h : lin_7 a + 7 = lin_7 b + 7) : a = b := by grind [lin_7]

theorem shape_7 (s : Shape) (h : s = .rect 9 34) : s.size = 306 := by subst h; rfl

end Block7


end LakeParallel.B6
