module
public import ModulePkg.Base

public section

@[expose] public def aVal_12 (x : Nat) : Nat := baseTransform 12 x + 12
@[simp] theorem a_lemma_12_0 (x : Nat) : aVal_12 (x + 2) = baseTransform 12 (x + 2) + 12 := rfl
@[simp] theorem a_lemma_12_1 (x : Nat) : aVal_12 (x + 13) = baseTransform 12 (x + 13) + 12 := rfl
@[simp] theorem a_lemma_12_2 (x : Nat) : aVal_12 (x + 2) = baseTransform 12 (x + 2) + 12 := rfl
@[simp] theorem a_lemma_12_3 (x : Nat) : aVal_12 (x + 12) = baseTransform 12 (x + 12) + 12 := rfl
@[simp] theorem a_lemma_12_4 (x : Nat) : aVal_12 (x + 7) = baseTransform 12 (x + 7) + 12 := rfl
@[simp] theorem a_lemma_12_5 (x : Nat) : aVal_12 (x + 8) = baseTransform 12 (x + 8) + 12 := rfl
@[simp] theorem a_lemma_12_6 (x : Nat) : aVal_12 (x + 1) = baseTransform 12 (x + 1) + 12 := rfl
@[simp] theorem a_lemma_12_7 (x : Nat) : aVal_12 (x + 6) = baseTransform 12 (x + 6) + 12 := rfl
@[simp] theorem a_lemma_12_8 (x : Nat) : aVal_12 (x + 13) = baseTransform 12 (x + 13) + 12 := rfl
@[simp] theorem a_lemma_12_9 (x : Nat) : aVal_12 (x + 12) = baseTransform 12 (x + 12) + 12 := rfl
@[simp] theorem a_lemma_12_10 (x : Nat) : aVal_12 (x + 13) = baseTransform 12 (x + 13) + 12 := rfl
@[simp] theorem a_lemma_12_11 (x : Nat) : aVal_12 (x + 6) = baseTransform 12 (x + 6) + 12 := rfl
theorem a_bound_12 (x y : Nat) (h : x ≤ y) : aVal_12 x ≤ aVal_12 y := by
  simp only [aVal_12]
  have := baseTransform_mono 12 x y h; omega

end

private theorem a_priv_12_0 (a b c : Nat) (h1 : a + 27 ≤ b) (h2 : b + 28 ≤ c) :
    aVal_12 a + 110 ≤ aVal_12 c := by
  simp only [aVal_12, baseTransform]; omega
private theorem a_priv_12_1 (a b c : Nat) (h1 : a + 8 ≤ b) (h2 : b + 3 ≤ c) :
    aVal_12 a + 22 ≤ aVal_12 c := by
  simp only [aVal_12, baseTransform]; omega
private theorem a_priv_12_2 (a b c : Nat) (h1 : a + 11 ≤ b) (h2 : b + 29 ≤ c) :
    aVal_12 a + 80 ≤ aVal_12 c := by
  simp only [aVal_12, baseTransform]; omega
private theorem a_priv_12_3 (a b c : Nat) (h1 : a + 14 ≤ b) (h2 : b + 8 ≤ c) :
    aVal_12 a + 44 ≤ aVal_12 c := by
  simp only [aVal_12, baseTransform]; omega
private theorem a_priv_12_4 (a b c : Nat) (h1 : a + 16 ≤ b) (h2 : b + 29 ≤ c) :
    aVal_12 a + 90 ≤ aVal_12 c := by
  simp only [aVal_12, baseTransform]; omega
private theorem a_priv_12_5 (a b c : Nat) (h1 : a + 18 ≤ b) (h2 : b + 7 ≤ c) :
    aVal_12 a + 50 ≤ aVal_12 c := by
  simp only [aVal_12, baseTransform]; omega
private theorem a_priv_12_6 (a b c : Nat) (h1 : a + 24 ≤ b) (h2 : b + 10 ≤ c) :
    aVal_12 a + 68 ≤ aVal_12 c := by
  simp only [aVal_12, baseTransform]; omega
private theorem a_priv_12_7 (a b c : Nat) (h1 : a + 2 ≤ b) (h2 : b + 10 ≤ c) :
    aVal_12 a + 24 ≤ aVal_12 c := by
  simp only [aVal_12, baseTransform]; omega
private theorem a_priv_12_8 (a b c : Nat) (h1 : a + 11 ≤ b) (h2 : b + 28 ≤ c) :
    aVal_12 a + 78 ≤ aVal_12 c := by
  simp only [aVal_12, baseTransform]; omega
private theorem a_priv_12_9 (a b c : Nat) (h1 : a + 18 ≤ b) (h2 : b + 17 ≤ c) :
    aVal_12 a + 70 ≤ aVal_12 c := by
  simp only [aVal_12, baseTransform]; omega
private theorem a_priv_12_10 (a b c : Nat) (h1 : a + 8 ≤ b) (h2 : b + 16 ≤ c) :
    aVal_12 a + 48 ≤ aVal_12 c := by
  simp only [aVal_12, baseTransform]; omega
private theorem a_priv_12_11 (a b c : Nat) (h1 : a + 13 ≤ b) (h2 : b + 9 ≤ c) :
    aVal_12 a + 44 ≤ aVal_12 c := by
  simp only [aVal_12, baseTransform]; omega
private theorem a_priv_12_12 (a b c : Nat) (h1 : a + 23 ≤ b) (h2 : b + 3 ≤ c) :
    aVal_12 a + 52 ≤ aVal_12 c := by
  simp only [aVal_12, baseTransform]; omega
private theorem a_priv_12_13 (a b c : Nat) (h1 : a + 6 ≤ b) (h2 : b + 19 ≤ c) :
    aVal_12 a + 50 ≤ aVal_12 c := by
  simp only [aVal_12, baseTransform]; omega
private theorem a_priv_12_14 (a b c : Nat) (h1 : a + 15 ≤ b) (h2 : b + 15 ≤ c) :
    aVal_12 a + 60 ≤ aVal_12 c := by
  simp only [aVal_12, baseTransform]; omega
private theorem a_priv_12_15 (a b c : Nat) (h1 : a + 4 ≤ b) (h2 : b + 8 ≤ c) :
    aVal_12 a + 24 ≤ aVal_12 c := by
  simp only [aVal_12, baseTransform]; omega
private theorem a_priv_12_16 (a b c : Nat) (h1 : a + 3 ≤ b) (h2 : b + 26 ≤ c) :
    aVal_12 a + 58 ≤ aVal_12 c := by
  simp only [aVal_12, baseTransform]; omega
private theorem a_priv_12_17 (a b c : Nat) (h1 : a + 6 ≤ b) (h2 : b + 14 ≤ c) :
    aVal_12 a + 40 ≤ aVal_12 c := by
  simp only [aVal_12, baseTransform]; omega
private theorem a_priv_12_18 (a b c : Nat) (h1 : a + 24 ≤ b) (h2 : b + 2 ≤ c) :
    aVal_12 a + 52 ≤ aVal_12 c := by
  simp only [aVal_12, baseTransform]; omega
private theorem a_priv_12_19 (a b c : Nat) (h1 : a + 8 ≤ b) (h2 : b + 13 ≤ c) :
    aVal_12 a + 42 ≤ aVal_12 c := by
  simp only [aVal_12, baseTransform]; omega
