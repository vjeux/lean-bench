import App.Model

namespace App

theorem quad7_0 (x y : Nat) (h : x + 2 ≤ y) : quad x + 8 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct7_1 (a : Account) (h : a.balance = 2) : a.balance + 9 > 0 := by
  omega

theorem list7_2 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 4)).length = xs.length := by
  simp

theorem quad7_3 (x y : Nat) (h : x + 5 ≤ y) : quad x + 20 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct7_4 (a : Account) (h : a.balance = 2) : a.balance + 2 > 0 := by
  omega

theorem list7_5 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 6)).length = xs.length := by
  simp

theorem quad7_6 (x y : Nat) (h : x + 2 ≤ y) : quad x + 8 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct7_7 (a : Account) (h : a.balance = 8) : a.balance + 4 > 0 := by
  omega

theorem list7_8 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 5)).length = xs.length := by
  simp

theorem quad7_9 (x y : Nat) (h : x + 4 ≤ y) : quad x + 16 ≤ quad y := by
  simp [quad_eq]; omega

end App
