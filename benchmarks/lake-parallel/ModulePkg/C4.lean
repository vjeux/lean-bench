module
public import ModulePkg.B8
public import ModulePkg.B9

public section

@[expose] public def cVal_4 (x : Nat) : Nat := bVal_8 x + bVal_9 x
theorem c_mono_4 (x y : Nat) (h : x ≤ y) : cVal_4 x ≤ cVal_4 y := by
  simp only [cVal_4]
  have h1 := b_mono_8 x y h
  have h2 := b_mono_9 x y h
  omega

end

private theorem c_priv_4_0 (x y : Nat) (h : x + 3 ≤ y) : cVal_4 x ≤ cVal_4 y := by
  exact c_mono_4 x y (by omega)
private theorem c_priv_4_1 (x y : Nat) (h : x + 2 ≤ y) : cVal_4 x ≤ cVal_4 y := by
  exact c_mono_4 x y (by omega)
private theorem c_priv_4_2 (x y : Nat) (h : x + 16 ≤ y) : cVal_4 x ≤ cVal_4 y := by
  exact c_mono_4 x y (by omega)
private theorem c_priv_4_3 (x y : Nat) (h : x + 8 ≤ y) : cVal_4 x ≤ cVal_4 y := by
  exact c_mono_4 x y (by omega)
private theorem c_priv_4_4 (x y : Nat) (h : x + 14 ≤ y) : cVal_4 x ≤ cVal_4 y := by
  exact c_mono_4 x y (by omega)
private theorem c_priv_4_5 (x y : Nat) (h : x + 5 ≤ y) : cVal_4 x ≤ cVal_4 y := by
  exact c_mono_4 x y (by omega)
private theorem c_priv_4_6 (x y : Nat) (h : x + 15 ≤ y) : cVal_4 x ≤ cVal_4 y := by
  exact c_mono_4 x y (by omega)
private theorem c_priv_4_7 (x y : Nat) (h : x + 14 ≤ y) : cVal_4 x ≤ cVal_4 y := by
  exact c_mono_4 x y (by omega)
private theorem c_priv_4_8 (x y : Nat) (h : x + 4 ≤ y) : cVal_4 x ≤ cVal_4 y := by
  exact c_mono_4 x y (by omega)
private theorem c_priv_4_9 (x y : Nat) (h : x + 13 ≤ y) : cVal_4 x ≤ cVal_4 y := by
  exact c_mono_4 x y (by omega)
private theorem c_priv_4_10 (x y : Nat) (h : x + 6 ≤ y) : cVal_4 x ≤ cVal_4 y := by
  exact c_mono_4 x y (by omega)
private theorem c_priv_4_11 (x y : Nat) (h : x + 5 ≤ y) : cVal_4 x ≤ cVal_4 y := by
  exact c_mono_4 x y (by omega)
private theorem c_priv_4_12 (x y : Nat) (h : x + 9 ≤ y) : cVal_4 x ≤ cVal_4 y := by
  exact c_mono_4 x y (by omega)
private theorem c_priv_4_13 (x y : Nat) (h : x + 16 ≤ y) : cVal_4 x ≤ cVal_4 y := by
  exact c_mono_4 x y (by omega)
private theorem c_priv_4_14 (x y : Nat) (h : x + 4 ≤ y) : cVal_4 x ≤ cVal_4 y := by
  exact c_mono_4 x y (by omega)
