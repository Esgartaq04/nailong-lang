nailong add(a, a) {   // expect error: 1:16: already defined
    a
}

nailong main() {
    print(add(1, 2))
}
