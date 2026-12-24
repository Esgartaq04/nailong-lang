nailong f() {
    1
}

nailong main() {
    print("before")   // expect: before
    print([f, 1] == [f, 2])   // expect error: 7:18: cannot compare functions
}
