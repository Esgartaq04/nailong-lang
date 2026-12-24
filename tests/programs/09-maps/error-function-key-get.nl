nailong f() {
    1
}

nailong main() {
    print("before")   // expect: before
    print(get(%{}, f))   // expect error: 7:11: type error
}
