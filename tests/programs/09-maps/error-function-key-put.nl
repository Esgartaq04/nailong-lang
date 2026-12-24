nailong f() {
    1
}

nailong main() {
    print("before")   // expect: before
    let m = put(%{}, f, 1)   // expect error: 7:13: type error
}
