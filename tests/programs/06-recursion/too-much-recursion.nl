// expect error: too much recursion
nailong f(n) { f(n + 1) }

nailong main() {
    f(0)
}
