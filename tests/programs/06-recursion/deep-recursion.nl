// depth(10000) is 10,000 nested calls.
nailong depth(n) {
    if n == 1 { 1 } else { 1 + depth(n - 1) }
}

nailong main() {
    print(depth(10000))   // expect: 10000
}
