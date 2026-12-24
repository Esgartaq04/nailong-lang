// The first items differ, so the functions are never compared.
nailong f() {
    1
}

nailong main() {
    print([1, f] == [2, f])   // expect: false
    print([1, f] != [2, f])   // expect: true
}
