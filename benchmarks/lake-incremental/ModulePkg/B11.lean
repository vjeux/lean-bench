module
public import ModulePkg.A2
public import ModulePkg.A3

public section

@[expose] public def bVal_11 (x : Nat) : Nat := aVal_2 x + aVal_3 x
theorem b_mono_11 (x y : Nat) (h : x ≤ y) : bVal_11 x ≤ bVal_11 y := by
  simp only [bVal_11]
  have h1 := a_bound_2 x y h
  have h2 := a_bound_3 x y h
  omega

end

private theorem b_priv_11_0 (x y : Nat) (h : x + 18 ≤ y) : bVal_11 x + 72 ≤ bVal_11 y := by
  simp only [bVal_11, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_11_1 (x y : Nat) (h : x + 19 ≤ y) : bVal_11 x + 76 ≤ bVal_11 y := by
  simp only [bVal_11, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_11_2 (x y : Nat) (h : x + 7 ≤ y) : bVal_11 x + 28 ≤ bVal_11 y := by
  simp only [bVal_11, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_11_3 (x y : Nat) (h : x + 16 ≤ y) : bVal_11 x + 64 ≤ bVal_11 y := by
  simp only [bVal_11, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_11_4 (x y : Nat) (h : x + 13 ≤ y) : bVal_11 x + 52 ≤ bVal_11 y := by
  simp only [bVal_11, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_11_5 (x y : Nat) (h : x + 13 ≤ y) : bVal_11 x + 52 ≤ bVal_11 y := by
  simp only [bVal_11, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_11_6 (x y : Nat) (h : x + 12 ≤ y) : bVal_11 x + 48 ≤ bVal_11 y := by
  simp only [bVal_11, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_11_7 (x y : Nat) (h : x + 3 ≤ y) : bVal_11 x + 12 ≤ bVal_11 y := by
  simp only [bVal_11, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_11_8 (x y : Nat) (h : x + 22 ≤ y) : bVal_11 x + 88 ≤ bVal_11 y := by
  simp only [bVal_11, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_11_9 (x y : Nat) (h : x + 14 ≤ y) : bVal_11 x + 56 ≤ bVal_11 y := by
  simp only [bVal_11, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_11_10 (x y : Nat) (h : x + 4 ≤ y) : bVal_11 x + 16 ≤ bVal_11 y := by
  simp only [bVal_11, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_11_11 (x y : Nat) (h : x + 22 ≤ y) : bVal_11 x + 88 ≤ bVal_11 y := by
  simp only [bVal_11, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_11_12 (x y : Nat) (h : x + 15 ≤ y) : bVal_11 x + 60 ≤ bVal_11 y := by
  simp only [bVal_11, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_11_13 (x y : Nat) (h : x + 23 ≤ y) : bVal_11 x + 92 ≤ bVal_11 y := by
  simp only [bVal_11, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_11_14 (x y : Nat) (h : x + 18 ≤ y) : bVal_11 x + 72 ≤ bVal_11 y := by
  simp only [bVal_11, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_11_15 (x y : Nat) (h : x + 5 ≤ y) : bVal_11 x + 20 ≤ bVal_11 y := by
  simp only [bVal_11, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_11_16 (x y : Nat) (h : x + 12 ≤ y) : bVal_11 x + 48 ≤ bVal_11 y := by
  simp only [bVal_11, aVal_2, aVal_3, baseTransform]; omega
private theorem b_priv_11_17 (x y : Nat) (h : x + 14 ≤ y) : bVal_11 x + 56 ≤ bVal_11 y := by
  simp only [bVal_11, aVal_2, aVal_3, baseTransform]; omega
