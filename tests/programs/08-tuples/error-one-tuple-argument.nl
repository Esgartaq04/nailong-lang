nailong pair(a, b) {
    print((a, b))
}

nailong main() {
    pair(1, 2)   // expect: (1, 2)
    pair((1, 2))   // expect error: 7:5: expected 2 arguments, got 1
}
