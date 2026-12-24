nailong f() {
    1
}

nailong main() {
    print([1] == [1, f])   // expect: false
    print([] == [f])   // expect: false
    print([[1], f] == [[1, 2], f])   // expect: false
    print(f == [f])   // expect: false
}
