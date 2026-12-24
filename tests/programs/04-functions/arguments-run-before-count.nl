nailong one(x) { x }

nailong main() {
    one(print("first"), print("second"))   // expect error: 4:5: expected 1 arguments, got 2
    // expect: first
    // expect: second
}
