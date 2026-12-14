module
public import ModulePkg.B4
public import ModulePkg.B5

public section

@[expose] public def cVal_2 (x : Nat) : Nat := bVal_4 x + bVal_5 x
theorem c_mono_2 (x y : Nat) (h : x ≤ y) : cVal_2 x ≤ cVal_2 y := by
  simp only [cVal_2]
  have h1 := b_mono_4 x y h
  have h2 := b_mono_5 x y h
  omega

end

private theorem c_priv_2_0 (x y : Nat) (h : x + 13 ≤ y) : cVal_2 x ≤ cVal_2 y := by
  exact c_mono_2 x y (by omega)
private theorem c_priv_2_1 (x y : Nat) (h : x + 18 ≤ y) : cVal_2 x ≤ cVal_2 y := by
  exact c_mono_2 x y (by omega)
private theorem c_priv_2_2 (x y : Nat) (h : x + 9 ≤ y) : cVal_2 x ≤ cVal_2 y := by
  exact c_mono_2 x y (by omega)
private theorem c_priv_2_3 (x y : Nat) (h : x + 6 ≤ y) : cVal_2 x ≤ cVal_2 y := by
  exact c_mono_2 x y (by omega)
private theorem c_priv_2_4 (x y : Nat) (h : x + 14 ≤ y) : cVal_2 x ≤ cVal_2 y := by
  exact c_mono_2 x y (by omega)
private theorem c_priv_2_5 (x y : Nat) (h : x + 7 ≤ y) : cVal_2 x ≤ cVal_2 y := by
  exact c_mono_2 x y (by omega)
private theorem c_priv_2_6 (x y : Nat) (h : x + 17 ≤ y) : cVal_2 x ≤ cVal_2 y := by
  exact c_mono_2 x y (by omega)
private theorem c_priv_2_7 (x y : Nat) (h : x + 6 ≤ y) : cVal_2 x ≤ cVal_2 y := by
  exact c_mono_2 x y (by omega)
private theorem c_priv_2_8 (x y : Nat) (h : x + 2 ≤ y) : cVal_2 x ≤ cVal_2 y := by
  exact c_mono_2 x y (by omega)
private theorem c_priv_2_9 (x y : Nat) (h : x + 15 ≤ y) : cVal_2 x ≤ cVal_2 y := by
  exact c_mono_2 x y (by omega)
private theorem c_priv_2_10 (x y : Nat) (h : x + 3 ≤ y) : cVal_2 x ≤ cVal_2 y := by
  exact c_mono_2 x y (by omega)
private theorem c_priv_2_11 (x y : Nat) (h : x + 11 ≤ y) : cVal_2 x ≤ cVal_2 y := by
  exact c_mono_2 x y (by omega)
private theorem c_priv_2_12 (x y : Nat) (h : x + 19 ≤ y) : cVal_2 x ≤ cVal_2 y := by
  exact c_mono_2 x y (by omega)
private theorem c_priv_2_13 (x y : Nat) (h : x + 9 ≤ y) : cVal_2 x ≤ cVal_2 y := by
  exact c_mono_2 x y (by omega)
private theorem c_priv_2_14 (x y : Nat) (h : x + 1 ≤ y) : cVal_2 x ≤ cVal_2 y := by
  exact c_mono_2 x y (by omega)
