module
public import ModulePkg.Base

public section

@[expose] public def aVal_18 (x : Nat) : Nat := baseTransform 18 x + 18
@[simp] theorem a_lemma_18_0 (x : Nat) : aVal_18 (x + 6) = baseTransform 18 (x + 6) + 18 := rfl
@[simp] theorem a_lemma_18_1 (x : Nat) : aVal_18 (x + 7) = baseTransform 18 (x + 7) + 18 := rfl
@[simp] theorem a_lemma_18_2 (x : Nat) : aVal_18 (x + 13) = baseTransform 18 (x + 13) + 18 := rfl
@[simp] theorem a_lemma_18_3 (x : Nat) : aVal_18 (x + 3) = baseTransform 18 (x + 3) + 18 := rfl
@[simp] theorem a_lemma_18_4 (x : Nat) : aVal_18 (x + 13) = baseTransform 18 (x + 13) + 18 := rfl
@[simp] theorem a_lemma_18_5 (x : Nat) : aVal_18 (x + 11) = baseTransform 18 (x + 11) + 18 := rfl
@[simp] theorem a_lemma_18_6 (x : Nat) : aVal_18 (x + 3) = baseTransform 18 (x + 3) + 18 := rfl
@[simp] theorem a_lemma_18_7 (x : Nat) : aVal_18 (x + 12) = baseTransform 18 (x + 12) + 18 := rfl
@[simp] theorem a_lemma_18_8 (x : Nat) : aVal_18 (x + 13) = baseTransform 18 (x + 13) + 18 := rfl
@[simp] theorem a_lemma_18_9 (x : Nat) : aVal_18 (x + 8) = baseTransform 18 (x + 8) + 18 := rfl
@[simp] theorem a_lemma_18_10 (x : Nat) : aVal_18 (x + 10) = baseTransform 18 (x + 10) + 18 := rfl
@[simp] theorem a_lemma_18_11 (x : Nat) : aVal_18 (x + 13) = baseTransform 18 (x + 13) + 18 := rfl
theorem a_bound_18 (x y : Nat) (h : x ≤ y) : aVal_18 x ≤ aVal_18 y := by
  simp only [aVal_18]
  have := baseTransform_mono 18 x y h; omega

end

private theorem a_priv_18_0 (a b c : Nat) (h1 : a + 26 ≤ b) (h2 : b + 7 ≤ c) :
    aVal_18 a + 66 ≤ aVal_18 c := by
  simp only [aVal_18, baseTransform]; omega
private theorem a_priv_18_1 (a b c : Nat) (h1 : a + 25 ≤ b) (h2 : b + 16 ≤ c) :
    aVal_18 a + 82 ≤ aVal_18 c := by
  simp only [aVal_18, baseTransform]; omega
private theorem a_priv_18_2 (a b c : Nat) (h1 : a + 10 ≤ b) (h2 : b + 25 ≤ c) :
    aVal_18 a + 70 ≤ aVal_18 c := by
  simp only [aVal_18, baseTransform]; omega
private theorem a_priv_18_3 (a b c : Nat) (h1 : a + 29 ≤ b) (h2 : b + 18 ≤ c) :
    aVal_18 a + 94 ≤ aVal_18 c := by
  simp only [aVal_18, baseTransform]; omega
private theorem a_priv_18_4 (a b c : Nat) (h1 : a + 22 ≤ b) (h2 : b + 2 ≤ c) :
    aVal_18 a + 48 ≤ aVal_18 c := by
  simp only [aVal_18, baseTransform]; omega
private theorem a_priv_18_5 (a b c : Nat) (h1 : a + 15 ≤ b) (h2 : b + 18 ≤ c) :
    aVal_18 a + 66 ≤ aVal_18 c := by
  simp only [aVal_18, baseTransform]; omega
private theorem a_priv_18_6 (a b c : Nat) (h1 : a + 12 ≤ b) (h2 : b + 19 ≤ c) :
    aVal_18 a + 62 ≤ aVal_18 c := by
  simp only [aVal_18, baseTransform]; omega
private theorem a_priv_18_7 (a b c : Nat) (h1 : a + 27 ≤ b) (h2 : b + 12 ≤ c) :
    aVal_18 a + 78 ≤ aVal_18 c := by
  simp only [aVal_18, baseTransform]; omega
private theorem a_priv_18_8 (a b c : Nat) (h1 : a + 5 ≤ b) (h2 : b + 12 ≤ c) :
    aVal_18 a + 34 ≤ aVal_18 c := by
  simp only [aVal_18, baseTransform]; omega
private theorem a_priv_18_9 (a b c : Nat) (h1 : a + 22 ≤ b) (h2 : b + 8 ≤ c) :
    aVal_18 a + 60 ≤ aVal_18 c := by
  simp only [aVal_18, baseTransform]; omega
private theorem a_priv_18_10 (a b c : Nat) (h1 : a + 10 ≤ b) (h2 : b + 15 ≤ c) :
    aVal_18 a + 50 ≤ aVal_18 c := by
  simp only [aVal_18, baseTransform]; omega
private theorem a_priv_18_11 (a b c : Nat) (h1 : a + 19 ≤ b) (h2 : b + 11 ≤ c) :
    aVal_18 a + 60 ≤ aVal_18 c := by
  simp only [aVal_18, baseTransform]; omega
private theorem a_priv_18_12 (a b c : Nat) (h1 : a + 6 ≤ b) (h2 : b + 21 ≤ c) :
    aVal_18 a + 54 ≤ aVal_18 c := by
  simp only [aVal_18, baseTransform]; omega
private theorem a_priv_18_13 (a b c : Nat) (h1 : a + 19 ≤ b) (h2 : b + 6 ≤ c) :
    aVal_18 a + 50 ≤ aVal_18 c := by
  simp only [aVal_18, baseTransform]; omega
private theorem a_priv_18_14 (a b c : Nat) (h1 : a + 7 ≤ b) (h2 : b + 13 ≤ c) :
    aVal_18 a + 40 ≤ aVal_18 c := by
  simp only [aVal_18, baseTransform]; omega
private theorem a_priv_18_15 (a b c : Nat) (h1 : a + 9 ≤ b) (h2 : b + 21 ≤ c) :
    aVal_18 a + 60 ≤ aVal_18 c := by
  simp only [aVal_18, baseTransform]; omega
private theorem a_priv_18_16 (a b c : Nat) (h1 : a + 2 ≤ b) (h2 : b + 5 ≤ c) :
    aVal_18 a + 14 ≤ aVal_18 c := by
  simp only [aVal_18, baseTransform]; omega
private theorem a_priv_18_17 (a b c : Nat) (h1 : a + 25 ≤ b) (h2 : b + 11 ≤ c) :
    aVal_18 a + 72 ≤ aVal_18 c := by
  simp only [aVal_18, baseTransform]; omega
private theorem a_priv_18_18 (a b c : Nat) (h1 : a + 15 ≤ b) (h2 : b + 4 ≤ c) :
    aVal_18 a + 38 ≤ aVal_18 c := by
  simp only [aVal_18, baseTransform]; omega
private theorem a_priv_18_19 (a b c : Nat) (h1 : a + 5 ≤ b) (h2 : b + 1 ≤ c) :
    aVal_18 a + 12 ≤ aVal_18 c := by
  simp only [aVal_18, baseTransform]; omega
