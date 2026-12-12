/-!
# Native runtime (compiled executable)

Compiled to native code by `lake build` and timed at runtime only. Stresses four distinct native
runtime and codegen bottlenecks:
1. Allocation & reference counting (`BinaryTrees`, `RBMap`),
2. Subquadratic big-`Nat` division and GCD (`BigNatGcd`: Burnikel-Ziegler vs schoolbook),
3. Tight `ByteArray` / `UInt64` scalar loops (`XXH64` & `SHA256`: `flattenStructParams` / `ScalarArgs`),
4. UTF-8 `String` / `ByteArray` byte scanning (`JsonScan`).
-/

namespace BinaryTrees

inductive Tree where
  | nil
  | node (l r : Tree)

instance : Inhabited Tree := ⟨.nil⟩

partial def make' (n d : UInt32) : Tree :=
  if d = 0 then .node .nil .nil
  else .node (make' n (d - 1)) (make' (n + 1) (d - 1))

def make (d : UInt32) : Tree := make' d d

def check : Tree → UInt32
  | .nil => 0
  | .node l r => 1 + check l + check r

partial def sumT (d i t : UInt32) : UInt32 :=
  if i = 0 then t
  else sumT d (i - 1) (t + check (make d))

def run (n : Nat) : UInt32 := Id.run do
  let minN := 4
  let maxN := max (minN + 2) n
  let mut acc := check (make (.ofNat (maxN + 1)))
  let long := make (.ofNat maxN)
  let mut d := minN
  while d ≤ maxN do
    acc := acc + sumT (.ofNat d) (.ofNat (2 ^ (maxN - d + minN))) 0
    d := d + 2
  return acc + check long

end BinaryTrees

namespace RBMap

inductive Color where | red | black
inductive Tree where
  | leaf
  | node : Color → Tree → Nat → Bool → Tree → Tree

def fold (f : Nat → Bool → σ → σ) : Tree → σ → σ
  | .leaf, b => b
  | .node _ l k v r, b => fold f r (f k v (fold f l b))

@[inline] def balance1 : Nat → Bool → Tree → Tree → Tree
  | kv, vv, t, .node _ (.node .red l kx vx r₁) ky vy r₂ =>
    .node .red (.node .black l kx vx r₁) ky vy (.node .black r₂ kv vv t)
  | kv, vv, t, .node _ l₁ ky vy (.node .red l₂ kx vx r) =>
    .node .red (.node .black l₁ ky vy l₂) kx vx (.node .black r kv vv t)
  | kv, vv, t, .node _ l ky vy r => .node .black (.node .red l ky vy r) kv vv t
  | _, _, _, _ => .leaf

@[inline] def balance2 : Tree → Nat → Bool → Tree → Tree
  | t, kv, vv, .node _ (.node .red l kx₁ vx₁ r₁) ky vy r₂ =>
    .node .red (.node .black t kv vv l) kx₁ vx₁ (.node .black r₁ ky vy r₂)
  | t, kv, vv, .node _ l₁ ky vy (.node .red l₂ kx₂ vx₂ r₂) =>
    .node .red (.node .black t kv vv l₁) ky vy (.node .black l₂ kx₂ vx₂ r₂)
  | t, kv, vv, .node _ l ky vy r => .node .black t kv vv (.node .red l ky vy r)
  | _, _, _, _ => .leaf

def isRed : Tree → Bool
  | .node .red .. => true
  | _ => false

def ins (kx : Nat) (vx : Bool) : Tree → Tree
  | .leaf => .node .red .leaf kx vx .leaf
  | .node .red a ky vy b =>
    if kx < ky then .node .red (ins kx vx a) ky vy b
    else if kx = ky then .node .red a kx vx b
    else .node .red a ky vy (ins kx vx b)
  | .node .black a ky vy b =>
    if kx < ky then
      if isRed a then balance1 ky vy b (ins kx vx a)
      else .node .black (ins kx vx a) ky vy b
    else if kx = ky then .node .black a kx vx b
    else if isRed b then balance2 a ky vy (ins kx vx b)
    else .node .black a ky vy (ins kx vx b)

def setBlack : Tree → Tree
  | .node _ l k v r => .node .black l k v r
  | e => e

def insert (k : Nat) (v : Bool) (t : Tree) : Tree :=
  if isRed t then setBlack (ins k v t) else ins k v t

def mkMapAux : Nat → Tree → Tree
  | 0, m => m
  | n + 1, m => mkMapAux n (insert n (n % 10 = 0) m)

def run (n : Nat) : Nat :=
  fold (fun _ v r => if v then r + 1 else r) (mkMapAux n .leaf) 0

end RBMap

namespace BigNatGcd

/-- Stress subquadratic big-`Nat` multiplication, division, and GCD on 40k-bit Mersenne products. -/
def run : Nat := Id.run do
  let m1 := 2 ^ 19937 - 1
  let m2 := 2 ^ 11213 - 1
  let m3 := 2 ^ 9689 - 1
  let a := m1 * m2 * 37
  let b := m2 * m3 * 101
  let mut acc : Nat := 0
  for i in [:24] do
    let g := Nat.gcd (a + i * m2) (b + i * m2)
    let q := (a * (i + 3)) / (b + 1)
    acc := acc + (g % 1000000007) + (q % 1000000007)
  return acc

end BigNatGcd

namespace ByteKernels

@[inline] def rotl64 (x : UInt64) (r : UInt64) : UInt64 :=
  (x <<< r) ||| (x >>> (64 - r))

@[inline] def readU64LE (b : ByteArray) (i : Nat) : UInt64 :=
  (b.get! i).toUInt64 |||
  ((b.get! (i + 1)).toUInt64 <<< 8) |||
  ((b.get! (i + 2)).toUInt64 <<< 16) |||
  ((b.get! (i + 3)).toUInt64 <<< 24) |||
  ((b.get! (i + 4)).toUInt64 <<< 32) |||
  ((b.get! (i + 5)).toUInt64 <<< 40) |||
  ((b.get! (i + 6)).toUInt64 <<< 48) |||
  ((b.get! (i + 7)).toUInt64 <<< 56)

def mkPayload (n : Nat) : ByteArray := Id.run do
  let mut out := ByteArray.emptyWithCapacity n
  let mut s : UInt64 := 0x9E3779B97F4A7C15
  for _ in [:n] do
    s := s * 6364136223846793005 + 1442695040888963407
    out := out.push (s >>> 56).toUInt8
  return out

/-- XXH64-style 4-lane stripe hash over a large `ByteArray`. -/
def xxh64Run (b : ByteArray) (iters : Nat) : UInt64 := Id.run do
  let p1 : UInt64 := 0x9E3779B185EBCA87
  let p2 : UInt64 := 0xC2B2AE3D27D4EB4F
  let p3 : UInt64 := 0x165667B19E3779F9
  let n := b.size
  let mut total : UInt64 := 0
  for round in [:iters] do
    let seed := round.toUInt64 * p3
    let mut v1 := seed + p1 + p2
    let mut v2 := seed + p2
    let mut v3 := seed
    let mut v4 := seed - p1
    let mut i := 0
    while i + 32 ≤ n do
      v1 := rotl64 (v1 + readU64LE b i * p2) 31 * p1
      v2 := rotl64 (v2 + readU64LE b (i + 8) * p2) 31 * p1
      v3 := rotl64 (v3 + readU64LE b (i + 16) * p2) 31 * p1
      v4 := rotl64 (v4 + readU64LE b (i + 24) * p2) 31 * p1
      i := i + 32
    total := total ^^^ (rotl64 v1 1 + rotl64 v2 7 + rotl64 v3 12 + rotl64 v4 18)
  return total

/-- Byte scanner simulating a JSON tokenizer over a 4 MiB buffer. -/
def scanRun (b : ByteArray) (iters : Nat) : UInt64 := Id.run do
  let n := b.size
  let mut count : UInt64 := 0
  for _ in [:iters] do
    let mut i := 0
    let mut inStr := false
    while i < n do
      let c := b.get! i
      if c == 34 then
        inStr := !inStr
        count := count + 1
      else if !inStr && (c == 123 || c == 125 || c == 91 || c == 93 || c == 58 || c == 44) then
        count := count + 1
      i := i + 1
  return count

def run : UInt64 × UInt64 :=
  let buf := mkPayload (2 * 1024 * 1024)
  (xxh64Run buf 256, scanRun buf 64)

end ByteKernels

def main : IO Unit := do
  IO.println s!"binarytrees {BinaryTrees.run 19}"
  IO.println s!"rbmap {RBMap.run 3000000}"
  IO.println s!"bignatgcd {BigNatGcd.run}"
  let (h, c) := ByteKernels.run
  IO.println s!"bytekernels {h} {c}"
