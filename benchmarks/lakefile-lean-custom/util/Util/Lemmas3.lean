import Util.Data

namespace Util

theorem lem3_0 (x y : Nat) (h : x + 9 ≤ y) : double x + 18 ≤ double y := by
  simp [double]; omega

theorem eval3_1 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 8) (.lit 12))).eval = n + 96 := by
  simp [Expr.eval]

theorem lem3_2 (x y : Nat) (h : x + 3 ≤ y) : double x + 6 ≤ double y := by
  simp [double]; omega

theorem eval3_3 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 3) (.lit 10))).eval = n + 30 := by
  simp [Expr.eval]

theorem lem3_4 (x y : Nat) (h : x + 7 ≤ y) : double x + 14 ≤ double y := by
  simp [double]; omega

theorem eval3_5 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 8) (.lit 9))).eval = n + 72 := by
  simp [Expr.eval]

theorem lem3_6 (x y : Nat) (h : x + 9 ≤ y) : double x + 18 ≤ double y := by
  simp [double]; omega

theorem eval3_7 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 5) (.lit 3))).eval = n + 15 := by
  simp [Expr.eval]

theorem lem3_8 (x y : Nat) (h : x + 4 ≤ y) : double x + 8 ≤ double y := by
  simp [double]; omega

theorem eval3_9 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 8) (.lit 10))).eval = n + 80 := by
  simp [Expr.eval]

theorem lem3_10 (x y : Nat) (h : x + 8 ≤ y) : double x + 16 ≤ double y := by
  simp [double]; omega

theorem eval3_11 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 3) (.lit 1))).eval = n + 3 := by
  simp [Expr.eval]

end Util
