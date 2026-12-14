module
public import ModulePkg.A6
public import ModulePkg.A7

public section

@[expose] public def bVal_3 (x : Nat) : Nat := aVal_6 x + aVal_7 x
theorem b_mono_3 (x y : Nat) (h : x ≤ y) : bVal_3 x ≤ bVal_3 y := by
  simp only [bVal_3]
  have h1 := a_bound_6 x y h
  have h2 := a_bound_7 x y h
  omega

end

private theorem b_priv_3_0 (x y : Nat) (h : x + 23 ≤ y) : bVal_3 x + 92 ≤ bVal_3 y := by
  simp only [bVal_3, aVal_6, aVal_7, baseTransform]; omega
private theorem b_priv_3_1 (x y : Nat) (h : x + 22 ≤ y) : bVal_3 x + 88 ≤ bVal_3 y := by
  simp only [bVal_3, aVal_6, aVal_7, baseTransform]; omega
private theorem b_priv_3_2 (x y : Nat) (h : x + 21 ≤ y) : bVal_3 x + 84 ≤ bVal_3 y := by
  simp only [bVal_3, aVal_6, aVal_7, baseTransform]; omega
private theorem b_priv_3_3 (x y : Nat) (h : x + 4 ≤ y) : bVal_3 x + 16 ≤ bVal_3 y := by
  simp only [bVal_3, aVal_6, aVal_7, baseTransform]; omega
private theorem b_priv_3_4 (x y : Nat) (h : x + 12 ≤ y) : bVal_3 x + 48 ≤ bVal_3 y := by
  simp only [bVal_3, aVal_6, aVal_7, baseTransform]; omega
private theorem b_priv_3_5 (x y : Nat) (h : x + 8 ≤ y) : bVal_3 x + 32 ≤ bVal_3 y := by
  simp only [bVal_3, aVal_6, aVal_7, baseTransform]; omega
private theorem b_priv_3_6 (x y : Nat) (h : x + 5 ≤ y) : bVal_3 x + 20 ≤ bVal_3 y := by
  simp only [bVal_3, aVal_6, aVal_7, baseTransform]; omega
private theorem b_priv_3_7 (x y : Nat) (h : x + 4 ≤ y) : bVal_3 x + 16 ≤ bVal_3 y := by
  simp only [bVal_3, aVal_6, aVal_7, baseTransform]; omega
private theorem b_priv_3_8 (x y : Nat) (h : x + 8 ≤ y) : bVal_3 x + 32 ≤ bVal_3 y := by
  simp only [bVal_3, aVal_6, aVal_7, baseTransform]; omega
private theorem b_priv_3_9 (x y : Nat) (h : x + 4 ≤ y) : bVal_3 x + 16 ≤ bVal_3 y := by
  simp only [bVal_3, aVal_6, aVal_7, baseTransform]; omega
private theorem b_priv_3_10 (x y : Nat) (h : x + 17 ≤ y) : bVal_3 x + 68 ≤ bVal_3 y := by
  simp only [bVal_3, aVal_6, aVal_7, baseTransform]; omega
private theorem b_priv_3_11 (x y : Nat) (h : x + 19 ≤ y) : bVal_3 x + 76 ≤ bVal_3 y := by
  simp only [bVal_3, aVal_6, aVal_7, baseTransform]; omega
private theorem b_priv_3_12 (x y : Nat) (h : x + 9 ≤ y) : bVal_3 x + 36 ≤ bVal_3 y := by
  simp only [bVal_3, aVal_6, aVal_7, baseTransform]; omega
private theorem b_priv_3_13 (x y : Nat) (h : x + 21 ≤ y) : bVal_3 x + 84 ≤ bVal_3 y := by
  simp only [bVal_3, aVal_6, aVal_7, baseTransform]; omega
private theorem b_priv_3_14 (x y : Nat) (h : x + 16 ≤ y) : bVal_3 x + 64 ≤ bVal_3 y := by
  simp only [bVal_3, aVal_6, aVal_7, baseTransform]; omega
private theorem b_priv_3_15 (x y : Nat) (h : x + 15 ≤ y) : bVal_3 x + 60 ≤ bVal_3 y := by
  simp only [bVal_3, aVal_6, aVal_7, baseTransform]; omega
private theorem b_priv_3_16 (x y : Nat) (h : x + 1 ≤ y) : bVal_3 x + 4 ≤ bVal_3 y := by
  simp only [bVal_3, aVal_6, aVal_7, baseTransform]; omega
private theorem b_priv_3_17 (x y : Nat) (h : x + 13 ≤ y) : bVal_3 x + 52 ≤ bVal_3 y := by
  simp only [bVal_3, aVal_6, aVal_7, baseTransform]; omega
