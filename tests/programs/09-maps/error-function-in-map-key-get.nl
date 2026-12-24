nailong f() {
    1
}

nailong main() {
    print("before")   // expect: before
    print(get(%{}, %{1 => f}))   // expect error: 7:11: type error
}
