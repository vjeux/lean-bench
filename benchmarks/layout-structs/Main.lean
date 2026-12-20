/-
Arrays of structures of floats: an `Array Vec3` built, updated in place and summed 20 times; an
`Array Particle` (a structure of two `Vec3`s and a float) built and summed 20 times; and, as a
control, an `Array` of structures holding a `String`. The arguments' count is added to every size
and pass count (0 when run as the benchmark runs it), so that no compiler can fold the work away.
-/
structure Vec3 where
  x : Float
  y : Float
  z : Float
deriving Inhabited

structure Particle where
  pos : Vec3
  vel : Vec3
  mass : Float
deriving Inhabited

@[noinline] def sumVec3Array (arr : Array Vec3) (passes : Nat) : Float := Id.run do
  let n := arr.size
  let c1 : Float := 0.5
  let c2 : Float := 0.25
  let c3 : Float := 0.125
  let mut acc : Float := 0.0
  for _ in [:passes] do
    let mut i := 0
    while i < n do
      let p := arr[i]!
      acc := acc + p.x * c1 + p.y * c2 + p.z * c3
      i := i + 1
  return acc

@[noinline] def runArrayVec3 (n : Nat) (passes : Nat) : Float := Id.run do
  let mut arr : Array Vec3 := Array.emptyWithCapacity n
  let mut i := 0
  while i < n do
    let fi := i.toFloat
    arr := arr.push { x := fi, y := fi * 2.0 + 1.0, z := fi * 3.0 - 0.5 }
    i := i + 1
  let mut j := 0
  while j < n do
    let p := arr[j]!
    arr := arr.set! j { x := p.x + 1.0, y := p.y - 0.5, z := p.z * 0.5 }
    j := j + 1
  return sumVec3Array arr passes

@[noinline] def runNestedParticles (n : Nat) (passes : Nat) : Float := Id.run do
  let mut arr : Array Particle := Array.emptyWithCapacity n
  let mut i := 0
  while i < n do
    let fi := i.toFloat
    let pos : Vec3 := { x := fi, y := fi * 0.5, z := fi * 0.25 }
    let vel : Vec3 := { x := 1.0, y := -0.5, z := 0.25 }
    arr := arr.push { pos := pos, vel := vel, mass := 2.0 + fi * 0.001 }
    i := i + 1
  let mut acc : Float := 0.0
  for _ in [:passes] do
    let mut j := 0
    while j < n do
      let pt := arr[j]!
      acc := acc + (pt.pos.x + pt.vel.x) * pt.mass + pt.pos.y + pt.vel.y + pt.pos.z + pt.vel.z
      j := j + 1
  return acc

structure Labeled where
  tag : String
  val : Float
deriving Inhabited

@[noinline] def runNegativeControl (n : Nat) : Float := Id.run do
  let mut arr : Array Labeled := Array.emptyWithCapacity n
  for i in [:n] do
    arr := arr.push { tag := "ok", val := i.toFloat }
  let mut acc : Float := 0.0
  for i in [:n] do
    let item := arr[i]!
    acc := acc + item.val + item.tag.length.toFloat
  return acc

def main (args : List String) : IO Unit := do
  let z := args.length
  let r1 := runArrayVec3 (1000000 + z) (20 + z)
  let r2 := runNestedParticles (500000 + z) (20 + z)
  let r3 := runNegativeControl (1000 + z)
  IO.println s!"array_vec3       {r1.toUInt64}"
  IO.println s!"nested_particles {r2.toUInt64}"
  IO.println s!"neg_control      {r3.toUInt64}"
