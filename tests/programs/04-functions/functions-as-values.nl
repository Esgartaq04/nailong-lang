nailong add(a, b) { a + b }

nailong mul(a, b) { a * b }

nailong apply(f, a, b) { f(a, b) }

nailong pick(adding) { if adding { add } else { mul } }

nailong main() {
    print(apply(add, 2, 3))     // expect: 5
    let f = mul
    print(f(4, 5))              // expect: 20
    print(pick(true)(1, 2))     // expect: 3
    print(pick(false)(3, 4))    // expect: 12
}
