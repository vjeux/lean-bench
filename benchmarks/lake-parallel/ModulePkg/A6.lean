module
public import ModulePkg.Base

public section

@[expose] public def aVal_6 (x : Nat) : Nat := baseTransform 6 x + 6
@[simp] theorem a_lemma_6_0 (x : Nat) : aVal_6 (x + 9) = baseTransform 6 (x + 9) + 6 := rfl
@[simp] theorem a_lemma_6_1 (x : Nat) : aVal_6 (x + 10) = baseTransform 6 (x + 10) + 6 := rfl
@[simp] theorem a_lemma_6_2 (x : Nat) : aVal_6 (x + 5) = baseTransform 6 (x + 5) + 6 := rfl
@[simp] theorem a_lemma_6_3 (x : Nat) : aVal_6 (x + 13) = baseTransform 6 (x + 13) + 6 := rfl
@[simp] theorem a_lemma_6_4 (x : Nat) : aVal_6 (x + 6) = baseTransform 6 (x + 6) + 6 := rfl
@[simp] theorem a_lemma_6_5 (x : Nat) : aVal_6 (x + 2) = baseTransform 6 (x + 2) + 6 := rfl
@[simp] theorem a_lemma_6_6 (x : Nat) : aVal_6 (x + 12) = baseTransform 6 (x + 12) + 6 := rfl
@[simp] theorem a_lemma_6_7 (x : Nat) : aVal_6 (x + 10) = baseTransform 6 (x + 10) + 6 := rfl
@[simp] theorem a_lemma_6_8 (x : Nat) : aVal_6 (x + 3) = baseTransform 6 (x + 3) + 6 := rfl
@[simp] theorem a_lemma_6_9 (x : Nat) : aVal_6 (x + 13) = baseTransform 6 (x + 13) + 6 := rfl
@[simp] theorem a_lemma_6_10 (x : Nat) : aVal_6 (x + 10) = baseTransform 6 (x + 10) + 6 := rfl
@[simp] theorem a_lemma_6_11 (x : Nat) : aVal_6 (x + 8) = baseTransform 6 (x + 8) + 6 := rfl
theorem a_bound_6 (x y : Nat) (h : x ≤ y) : aVal_6 x ≤ aVal_6 y := by
  simp only [aVal_6]
  have := baseTransform_mono 6 x y h; omega

end

private theorem a_priv_6_0 (a b c : Nat) (h1 : a + 22 ≤ b) (h2 : b + 9 ≤ c) :
    aVal_6 a + 62 ≤ aVal_6 c := by
  simp only [aVal_6, baseTransform]; omega
private theorem a_priv_6_1 (a b c : Nat) (h1 : a + 13 ≤ b) (h2 : b + 22 ≤ c) :
    aVal_6 a + 70 ≤ aVal_6 c := by
  simp only [aVal_6, baseTransform]; omega
private theorem a_priv_6_2 (a b c : Nat) (h1 : a + 16 ≤ b) (h2 : b + 15 ≤ c) :
    aVal_6 a + 62 ≤ aVal_6 c := by
  simp only [aVal_6, baseTransform]; omega
private theorem a_priv_6_3 (a b c : Nat) (h1 : a + 5 ≤ b) (h2 : b + 7 ≤ c) :
    aVal_6 a + 24 ≤ aVal_6 c := by
  simp only [aVal_6, baseTransform]; omega
private theorem a_priv_6_4 (a b c : Nat) (h1 : a + 29 ≤ b) (h2 : b + 8 ≤ c) :
    aVal_6 a + 74 ≤ aVal_6 c := by
  simp only [aVal_6, baseTransform]; omega
private theorem a_priv_6_5 (a b c : Nat) (h1 : a + 11 ≤ b) (h2 : b + 26 ≤ c) :
    aVal_6 a + 74 ≤ aVal_6 c := by
  simp only [aVal_6, baseTransform]; omega
private theorem a_priv_6_6 (a b c : Nat) (h1 : a + 7 ≤ b) (h2 : b + 7 ≤ c) :
    aVal_6 a + 28 ≤ aVal_6 c := by
  simp only [aVal_6, baseTransform]; omega
private theorem a_priv_6_7 (a b c : Nat) (h1 : a + 3 ≤ b) (h2 : b + 22 ≤ c) :
    aVal_6 a + 50 ≤ aVal_6 c := by
  simp only [aVal_6, baseTransform]; omega
private theorem a_priv_6_8 (a b c : Nat) (h1 : a + 2 ≤ b) (h2 : b + 25 ≤ c) :
    aVal_6 a + 54 ≤ aVal_6 c := by
  simp only [aVal_6, baseTransform]; omega
private theorem a_priv_6_9 (a b c : Nat) (h1 : a + 14 ≤ b) (h2 : b + 10 ≤ c) :
    aVal_6 a + 48 ≤ aVal_6 c := by
  simp only [aVal_6, baseTransform]; omega
private theorem a_priv_6_10 (a b c : Nat) (h1 : a + 15 ≤ b) (h2 : b + 31 ≤ c) :
    aVal_6 a + 92 ≤ aVal_6 c := by
  simp only [aVal_6, baseTransform]; omega
private theorem a_priv_6_11 (a b c : Nat) (h1 : a + 18 ≤ b) (h2 : b + 8 ≤ c) :
    aVal_6 a + 52 ≤ aVal_6 c := by
  simp only [aVal_6, baseTransform]; omega
private theorem a_priv_6_12 (a b c : Nat) (h1 : a + 20 ≤ b) (h2 : b + 19 ≤ c) :
    aVal_6 a + 78 ≤ aVal_6 c := by
  simp only [aVal_6, baseTransform]; omega
private theorem a_priv_6_13 (a b c : Nat) (h1 : a + 7 ≤ b) (h2 : b + 24 ≤ c) :
    aVal_6 a + 62 ≤ aVal_6 c := by
  simp only [aVal_6, baseTransform]; omega
private theorem a_priv_6_14 (a b c : Nat) (h1 : a + 15 ≤ b) (h2 : b + 30 ≤ c) :
    aVal_6 a + 90 ≤ aVal_6 c := by
  simp only [aVal_6, baseTransform]; omega
private theorem a_priv_6_15 (a b c : Nat) (h1 : a + 19 ≤ b) (h2 : b + 12 ≤ c) :
    aVal_6 a + 62 ≤ aVal_6 c := by
  simp only [aVal_6, baseTransform]; omega
private theorem a_priv_6_16 (a b c : Nat) (h1 : a + 18 ≤ b) (h2 : b + 8 ≤ c) :
    aVal_6 a + 52 ≤ aVal_6 c := by
  simp only [aVal_6, baseTransform]; omega
private theorem a_priv_6_17 (a b c : Nat) (h1 : a + 2 ≤ b) (h2 : b + 30 ≤ c) :
    aVal_6 a + 64 ≤ aVal_6 c := by
  simp only [aVal_6, baseTransform]; omega
private theorem a_priv_6_18 (a b c : Nat) (h1 : a + 5 ≤ b) (h2 : b + 9 ≤ c) :
    aVal_6 a + 28 ≤ aVal_6 c := by
  simp only [aVal_6, baseTransform]; omega
private theorem a_priv_6_19 (a b c : Nat) (h1 : a + 19 ≤ b) (h2 : b + 30 ≤ c) :
    aVal_6 a + 98 ≤ aVal_6 c := by
  simp only [aVal_6, baseTransform]; omega
