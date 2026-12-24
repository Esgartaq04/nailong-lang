// A parameter list has no trailing comma.
nailong f(a,) {   // expect error: 2:13: unexpected
    a
}

nailong main() {
    print(f(1))
}
