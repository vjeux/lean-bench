module
public import ModulePkg.A4
public import ModulePkg.A5

public section

@[expose] public def bVal_2 (x : Nat) : Nat := aVal_4 x + aVal_5 x
theorem b_mono_2 (x y : Nat) (h : x ≤ y) : bVal_2 x ≤ bVal_2 y := by
  simp only [bVal_2]
  have h1 := a_bound_4 x y h
  have h2 := a_bound_5 x y h
  omega

end

private theorem b_priv_2_0 (x y : Nat) (h : x + 14 ≤ y) : bVal_2 x + 56 ≤ bVal_2 y := by
  simp only [bVal_2, aVal_4, aVal_5, baseTransform]; omega
private theorem b_priv_2_1 (x y : Nat) (h : x + 14 ≤ y) : bVal_2 x + 56 ≤ bVal_2 y := by
  simp only [bVal_2, aVal_4, aVal_5, baseTransform]; omega
private theorem b_priv_2_2 (x y : Nat) (h : x + 18 ≤ y) : bVal_2 x + 72 ≤ bVal_2 y := by
  simp only [bVal_2, aVal_4, aVal_5, baseTransform]; omega
private theorem b_priv_2_3 (x y : Nat) (h : x + 14 ≤ y) : bVal_2 x + 56 ≤ bVal_2 y := by
  simp only [bVal_2, aVal_4, aVal_5, baseTransform]; omega
private theorem b_priv_2_4 (x y : Nat) (h : x + 2 ≤ y) : bVal_2 x + 8 ≤ bVal_2 y := by
  simp only [bVal_2, aVal_4, aVal_5, baseTransform]; omega
private theorem b_priv_2_5 (x y : Nat) (h : x + 8 ≤ y) : bVal_2 x + 32 ≤ bVal_2 y := by
  simp only [bVal_2, aVal_4, aVal_5, baseTransform]; omega
private theorem b_priv_2_6 (x y : Nat) (h : x + 20 ≤ y) : bVal_2 x + 80 ≤ bVal_2 y := by
  simp only [bVal_2, aVal_4, aVal_5, baseTransform]; omega
private theorem b_priv_2_7 (x y : Nat) (h : x + 6 ≤ y) : bVal_2 x + 24 ≤ bVal_2 y := by
  simp only [bVal_2, aVal_4, aVal_5, baseTransform]; omega
private theorem b_priv_2_8 (x y : Nat) (h : x + 22 ≤ y) : bVal_2 x + 88 ≤ bVal_2 y := by
  simp only [bVal_2, aVal_4, aVal_5, baseTransform]; omega
private theorem b_priv_2_9 (x y : Nat) (h : x + 11 ≤ y) : bVal_2 x + 44 ≤ bVal_2 y := by
  simp only [bVal_2, aVal_4, aVal_5, baseTransform]; omega
private theorem b_priv_2_10 (x y : Nat) (h : x + 17 ≤ y) : bVal_2 x + 68 ≤ bVal_2 y := by
  simp only [bVal_2, aVal_4, aVal_5, baseTransform]; omega
private theorem b_priv_2_11 (x y : Nat) (h : x + 22 ≤ y) : bVal_2 x + 88 ≤ bVal_2 y := by
  simp only [bVal_2, aVal_4, aVal_5, baseTransform]; omega
private theorem b_priv_2_12 (x y : Nat) (h : x + 13 ≤ y) : bVal_2 x + 52 ≤ bVal_2 y := by
  simp only [bVal_2, aVal_4, aVal_5, baseTransform]; omega
private theorem b_priv_2_13 (x y : Nat) (h : x + 18 ≤ y) : bVal_2 x + 72 ≤ bVal_2 y := by
  simp only [bVal_2, aVal_4, aVal_5, baseTransform]; omega
private theorem b_priv_2_14 (x y : Nat) (h : x + 21 ≤ y) : bVal_2 x + 84 ≤ bVal_2 y := by
  simp only [bVal_2, aVal_4, aVal_5, baseTransform]; omega
private theorem b_priv_2_15 (x y : Nat) (h : x + 21 ≤ y) : bVal_2 x + 84 ≤ bVal_2 y := by
  simp only [bVal_2, aVal_4, aVal_5, baseTransform]; omega
private theorem b_priv_2_16 (x y : Nat) (h : x + 11 ≤ y) : bVal_2 x + 44 ≤ bVal_2 y := by
  simp only [bVal_2, aVal_4, aVal_5, baseTransform]; omega
private theorem b_priv_2_17 (x y : Nat) (h : x + 14 ≤ y) : bVal_2 x + 56 ≤ bVal_2 y := by
  simp only [bVal_2, aVal_4, aVal_5, baseTransform]; omega
