module
public import ModulePkg.A2
public import ModulePkg.A3

public section

@[expose] public def bVal_1 (x : Nat) : Nat := aVal_2 x + aVal_3 x
theorem b_mono_1 (x y : Nat) (h : x ≤ y) : bVal_1 x ≤ bVal_1 y := by
  simp only [bVal_1]
  have h1 := a_bound_2 x y h
  have h2 := a_bound_3 x y h
  omega

end

private theorem b_priv_1_0 (x y : Nat) (h : x + 14 ≤ y) : bVal_1 x + 56 ≤ bVal_1 y := by
  simp only [bVal_1, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_1_1 (x y : Nat) (h : x + 4 ≤ y) : bVal_1 x + 16 ≤ bVal_1 y := by
  simp only [bVal_1, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_1_2 (x y : Nat) (h : x + 2 ≤ y) : bVal_1 x + 8 ≤ bVal_1 y := by
  simp only [bVal_1, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_1_3 (x y : Nat) (h : x + 1 ≤ y) : bVal_1 x + 4 ≤ bVal_1 y := by
  simp only [bVal_1, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_1_4 (x y : Nat) (h : x + 23 ≤ y) : bVal_1 x + 92 ≤ bVal_1 y := by
  simp only [bVal_1, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_1_5 (x y : Nat) (h : x + 9 ≤ y) : bVal_1 x + 36 ≤ bVal_1 y := by
  simp only [bVal_1, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_1_6 (x y : Nat) (h : x + 6 ≤ y) : bVal_1 x + 24 ≤ bVal_1 y := by
  simp only [bVal_1, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_1_7 (x y : Nat) (h : x + 12 ≤ y) : bVal_1 x + 48 ≤ bVal_1 y := by
  simp only [bVal_1, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_1_8 (x y : Nat) (h : x + 5 ≤ y) : bVal_1 x + 20 ≤ bVal_1 y := by
  simp only [bVal_1, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_1_9 (x y : Nat) (h : x + 6 ≤ y) : bVal_1 x + 24 ≤ bVal_1 y := by
  simp only [bVal_1, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_1_10 (x y : Nat) (h : x + 14 ≤ y) : bVal_1 x + 56 ≤ bVal_1 y := by
  simp only [bVal_1, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_1_11 (x y : Nat) (h : x + 18 ≤ y) : bVal_1 x + 72 ≤ bVal_1 y := by
  simp only [bVal_1, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_1_12 (x y : Nat) (h : x + 10 ≤ y) : bVal_1 x + 40 ≤ bVal_1 y := by
  simp only [bVal_1, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_1_13 (x y : Nat) (h : x + 5 ≤ y) : bVal_1 x + 20 ≤ bVal_1 y := by
  simp only [bVal_1, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_1_14 (x y : Nat) (h : x + 20 ≤ y) : bVal_1 x + 80 ≤ bVal_1 y := by
  simp only [bVal_1, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_1_15 (x y : Nat) (h : x + 12 ≤ y) : bVal_1 x + 48 ≤ bVal_1 y := by
  simp only [bVal_1, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_1_16 (x y : Nat) (h : x + 19 ≤ y) : bVal_1 x + 76 ≤ bVal_1 y := by
  simp only [bVal_1, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_1_17 (x y : Nat) (h : x + 19 ≤ y) : bVal_1 x + 76 ≤ bVal_1 y := by
  simp only [bVal_1, aVal_2, aVal_3, baseTransform]; omega
