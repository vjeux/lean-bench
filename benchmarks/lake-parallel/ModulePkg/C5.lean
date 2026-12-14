module
public import ModulePkg.B10
public import ModulePkg.B11

public section

@[expose] public def cVal_5 (x : Nat) : Nat := bVal_10 x + bVal_11 x
theorem c_mono_5 (x y : Nat) (h : x ≤ y) : cVal_5 x ≤ cVal_5 y := by
  simp only [cVal_5]
  have h1 := b_mono_10 x y h
  have h2 := b_mono_11 x y h
  omega

end

private theorem c_priv_5_0 (x y : Nat) (h : x + 15 ≤ y) : cVal_5 x ≤ cVal_5 y := by
  exact c_mono_5 x y (by omega)
private theorem c_priv_5_1 (x y : Nat) (h : x + 17 ≤ y) : cVal_5 x ≤ cVal_5 y := by
  exact c_mono_5 x y (by omega)
private theorem c_priv_5_2 (x y : Nat) (h : x + 17 ≤ y) : cVal_5 x ≤ cVal_5 y := by
  exact c_mono_5 x y (by omega)
private theorem c_priv_5_3 (x y : Nat) (h : x + 2 ≤ y) : cVal_5 x ≤ cVal_5 y := by
  exact c_mono_5 x y (by omega)
private theorem c_priv_5_4 (x y : Nat) (h : x + 3 ≤ y) : cVal_5 x ≤ cVal_5 y := by
  exact c_mono_5 x y (by omega)
private theorem c_priv_5_5 (x y : Nat) (h : x + 1 ≤ y) : cVal_5 x ≤ cVal_5 y := by
  exact c_mono_5 x y (by omega)
private theorem c_priv_5_6 (x y : Nat) (h : x + 14 ≤ y) : cVal_5 x ≤ cVal_5 y := by
  exact c_mono_5 x y (by omega)
private theorem c_priv_5_7 (x y : Nat) (h : x + 4 ≤ y) : cVal_5 x ≤ cVal_5 y := by
  exact c_mono_5 x y (by omega)
private theorem c_priv_5_8 (x y : Nat) (h : x + 17 ≤ y) : cVal_5 x ≤ cVal_5 y := by
  exact c_mono_5 x y (by omega)
private theorem c_priv_5_9 (x y : Nat) (h : x + 16 ≤ y) : cVal_5 x ≤ cVal_5 y := by
  exact c_mono_5 x y (by omega)
private theorem c_priv_5_10 (x y : Nat) (h : x + 2 ≤ y) : cVal_5 x ≤ cVal_5 y := by
  exact c_mono_5 x y (by omega)
private theorem c_priv_5_11 (x y : Nat) (h : x + 14 ≤ y) : cVal_5 x ≤ cVal_5 y := by
  exact c_mono_5 x y (by omega)
private theorem c_priv_5_12 (x y : Nat) (h : x + 14 ≤ y) : cVal_5 x ≤ cVal_5 y := by
  exact c_mono_5 x y (by omega)
private theorem c_priv_5_13 (x y : Nat) (h : x + 12 ≤ y) : cVal_5 x ≤ cVal_5 y := by
  exact c_mono_5 x y (by omega)
private theorem c_priv_5_14 (x y : Nat) (h : x + 14 ≤ y) : cVal_5 x ≤ cVal_5 y := by
  exact c_mono_5 x y (by omega)
