nailong f() {
    1
}

nailong main() {
    print("before")   // expect: before
    print([f] == [f, f])   // expect error: 7:15: cannot compare functions
}
