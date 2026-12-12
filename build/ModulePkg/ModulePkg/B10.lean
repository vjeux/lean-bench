module
public import ModulePkg.A0
public import ModulePkg.A1

public section

@[expose] public def bVal_10 (x : Nat) : Nat := aVal_0 x + aVal_1 x
theorem b_mono_10 (x y : Nat) (h : x ≤ y) : bVal_10 x ≤ bVal_10 y := by
  simp only [bVal_10]
  have h1 := a_bound_0 x y h
  have h2 := a_bound_1 x y h
  omega

end

private theorem b_priv_10_0 (x y : Nat) (h : x + 20 ≤ y) : bVal_10 x + 80 ≤ bVal_10 y := by
  simp only [bVal_10, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_10_1 (x y : Nat) (h : x + 3 ≤ y) : bVal_10 x + 12 ≤ bVal_10 y := by
  simp only [bVal_10, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_10_2 (x y : Nat) (h : x + 3 ≤ y) : bVal_10 x + 12 ≤ bVal_10 y := by
  simp only [bVal_10, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_10_3 (x y : Nat) (h : x + 9 ≤ y) : bVal_10 x + 36 ≤ bVal_10 y := by
  simp only [bVal_10, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_10_4 (x y : Nat) (h : x + 20 ≤ y) : bVal_10 x + 80 ≤ bVal_10 y := by
  simp only [bVal_10, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_10_5 (x y : Nat) (h : x + 9 ≤ y) : bVal_10 x + 36 ≤ bVal_10 y := by
  simp only [bVal_10, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_10_6 (x y : Nat) (h : x + 1 ≤ y) : bVal_10 x + 4 ≤ bVal_10 y := by
  simp only [bVal_10, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_10_7 (x y : Nat) (h : x + 22 ≤ y) : bVal_10 x + 88 ≤ bVal_10 y := by
  simp only [bVal_10, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_10_8 (x y : Nat) (h : x + 7 ≤ y) : bVal_10 x + 28 ≤ bVal_10 y := by
  simp only [bVal_10, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_10_9 (x y : Nat) (h : x + 3 ≤ y) : bVal_10 x + 12 ≤ bVal_10 y := by
  simp only [bVal_10, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_10_10 (x y : Nat) (h : x + 4 ≤ y) : bVal_10 x + 16 ≤ bVal_10 y := by
  simp only [bVal_10, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_10_11 (x y : Nat) (h : x + 16 ≤ y) : bVal_10 x + 64 ≤ bVal_10 y := by
  simp only [bVal_10, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_10_12 (x y : Nat) (h : x + 11 ≤ y) : bVal_10 x + 44 ≤ bVal_10 y := by
  simp only [bVal_10, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_10_13 (x y : Nat) (h : x + 12 ≤ y) : bVal_10 x + 48 ≤ bVal_10 y := by
  simp only [bVal_10, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_10_14 (x y : Nat) (h : x + 1 ≤ y) : bVal_10 x + 4 ≤ bVal_10 y := by
  simp only [bVal_10, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_10_15 (x y : Nat) (h : x + 1 ≤ y) : bVal_10 x + 4 ≤ bVal_10 y := by
  simp only [bVal_10, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_10_16 (x y : Nat) (h : x + 19 ≤ y) : bVal_10 x + 76 ≤ bVal_10 y := by
  simp only [bVal_10, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_10_17 (x y : Nat) (h : x + 19 ≤ y) : bVal_10 x + 76 ≤ bVal_10 y := by
  simp only [bVal_10, aVal_0, aVal_1, baseTransform]; omega
