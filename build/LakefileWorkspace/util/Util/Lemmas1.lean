import Util.Data

namespace Util

theorem lem1_0 (x y : Nat) (h : x + 7 ≤ y) : double x + 14 ≤ double y := by
  simp [double]; omega

theorem eval1_1 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 8) (.lit 12))).eval = n + 96 := by
  simp [Expr.eval]

theorem lem1_2 (x y : Nat) (h : x + 7 ≤ y) : double x + 14 ≤ double y := by
  simp [double]; omega

theorem eval1_3 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 5) (.lit 3))).eval = n + 15 := by
  simp [Expr.eval]

theorem lem1_4 (x y : Nat) (h : x + 7 ≤ y) : double x + 14 ≤ double y := by
  simp [double]; omega

theorem eval1_5 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 4) (.lit 12))).eval = n + 48 := by
  simp [Expr.eval]

theorem lem1_6 (x y : Nat) (h : x + 8 ≤ y) : double x + 16 ≤ double y := by
  simp [double]; omega

theorem eval1_7 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 8) (.lit 1))).eval = n + 8 := by
  simp [Expr.eval]

theorem lem1_8 (x y : Nat) (h : x + 9 ≤ y) : double x + 18 ≤ double y := by
  simp [double]; omega

theorem eval1_9 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 2) (.lit 9))).eval = n + 18 := by
  simp [Expr.eval]

theorem lem1_10 (x y : Nat) (h : x + 4 ≤ y) : double x + 8 ≤ double y := by
  simp [double]; omega

theorem eval1_11 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 6) (.lit 5))).eval = n + 30 := by
  simp [Expr.eval]

end Util
