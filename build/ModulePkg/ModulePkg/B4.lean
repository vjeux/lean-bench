module
public import ModulePkg.A8
public import ModulePkg.A9

public section

@[expose] public def bVal_4 (x : Nat) : Nat := aVal_8 x + aVal_9 x
theorem b_mono_4 (x y : Nat) (h : x ≤ y) : bVal_4 x ≤ bVal_4 y := by
  simp only [bVal_4]
  have h1 := a_bound_8 x y h
  have h2 := a_bound_9 x y h
  omega

end

private theorem b_priv_4_0 (x y : Nat) (h : x + 20 ≤ y) : bVal_4 x + 80 ≤ bVal_4 y := by
  simp only [bVal_4, aVal_8, aVal_9, baseTransform]; omega
private theorem b_priv_4_1 (x y : Nat) (h : x + 11 ≤ y) : bVal_4 x + 44 ≤ bVal_4 y := by
  simp only [bVal_4, aVal_8, aVal_9, baseTransform]; omega
private theorem b_priv_4_2 (x y : Nat) (h : x + 14 ≤ y) : bVal_4 x + 56 ≤ bVal_4 y := by
  simp only [bVal_4, aVal_8, aVal_9, baseTransform]; omega
private theorem b_priv_4_3 (x y : Nat) (h : x + 18 ≤ y) : bVal_4 x + 72 ≤ bVal_4 y := by
  simp only [bVal_4, aVal_8, aVal_9, baseTransform]; omega
private theorem b_priv_4_4 (x y : Nat) (h : x + 14 ≤ y) : bVal_4 x + 56 ≤ bVal_4 y := by
  simp only [bVal_4, aVal_8, aVal_9, baseTransform]; omega
private theorem b_priv_4_5 (x y : Nat) (h : x + 15 ≤ y) : bVal_4 x + 60 ≤ bVal_4 y := by
  simp only [bVal_4, aVal_8, aVal_9, baseTransform]; omega
private theorem b_priv_4_6 (x y : Nat) (h : x + 22 ≤ y) : bVal_4 x + 88 ≤ bVal_4 y := by
  simp only [bVal_4, aVal_8, aVal_9, baseTransform]; omega
private theorem b_priv_4_7 (x y : Nat) (h : x + 14 ≤ y) : bVal_4 x + 56 ≤ bVal_4 y := by
  simp only [bVal_4, aVal_8, aVal_9, baseTransform]; omega
private theorem b_priv_4_8 (x y : Nat) (h : x + 4 ≤ y) : bVal_4 x + 16 ≤ bVal_4 y := by
  simp only [bVal_4, aVal_8, aVal_9, baseTransform]; omega
private theorem b_priv_4_9 (x y : Nat) (h : x + 16 ≤ y) : bVal_4 x + 64 ≤ bVal_4 y := by
  simp only [bVal_4, aVal_8, aVal_9, baseTransform]; omega
private theorem b_priv_4_10 (x y : Nat) (h : x + 17 ≤ y) : bVal_4 x + 68 ≤ bVal_4 y := by
  simp only [bVal_4, aVal_8, aVal_9, baseTransform]; omega
private theorem b_priv_4_11 (x y : Nat) (h : x + 8 ≤ y) : bVal_4 x + 32 ≤ bVal_4 y := by
  simp only [bVal_4, aVal_8, aVal_9, baseTransform]; omega
private theorem b_priv_4_12 (x y : Nat) (h : x + 5 ≤ y) : bVal_4 x + 20 ≤ bVal_4 y := by
  simp only [bVal_4, aVal_8, aVal_9, baseTransform]; omega
private theorem b_priv_4_13 (x y : Nat) (h : x + 16 ≤ y) : bVal_4 x + 64 ≤ bVal_4 y := by
  simp only [bVal_4, aVal_8, aVal_9, baseTransform]; omega
private theorem b_priv_4_14 (x y : Nat) (h : x + 13 ≤ y) : bVal_4 x + 52 ≤ bVal_4 y := by
  simp only [bVal_4, aVal_8, aVal_9, baseTransform]; omega
private theorem b_priv_4_15 (x y : Nat) (h : x + 17 ≤ y) : bVal_4 x + 68 ≤ bVal_4 y := by
  simp only [bVal_4, aVal_8, aVal_9, baseTransform]; omega
private theorem b_priv_4_16 (x y : Nat) (h : x + 10 ≤ y) : bVal_4 x + 40 ≤ bVal_4 y := by
  simp only [bVal_4, aVal_8, aVal_9, baseTransform]; omega
private theorem b_priv_4_17 (x y : Nat) (h : x + 11 ≤ y) : bVal_4 x + 44 ≤ bVal_4 y := by
  simp only [bVal_4, aVal_8, aVal_9, baseTransform]; omega
