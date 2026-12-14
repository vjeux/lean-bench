import App.Model

namespace App

theorem quad1_0 (x y : Nat) (h : x + 9 ≤ y) : quad x + 36 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct1_1 (a : Account) (h : a.balance = 10) : a.balance + 2 > 0 := by
  omega

theorem list1_2 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 4)).length = xs.length := by
  simp

theorem quad1_3 (x y : Nat) (h : x + 7 ≤ y) : quad x + 28 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct1_4 (a : Account) (h : a.balance = 6) : a.balance + 5 > 0 := by
  omega

theorem list1_5 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 7)).length = xs.length := by
  simp

theorem quad1_6 (x y : Nat) (h : x + 8 ≤ y) : quad x + 32 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct1_7 (a : Account) (h : a.balance = 2) : a.balance + 7 > 0 := by
  omega

theorem list1_8 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 8)).length = xs.length := by
  simp

theorem quad1_9 (x y : Nat) (h : x + 6 ≤ y) : quad x + 24 ≤ quad y := by
  simp [quad_eq]; omega

end App
