nailong main() {
    print(outer(1))   // expect: 4
}

nailong outer(n) {
    inner(n) * 2
}

nailong inner(n) {
    n + 1
}
