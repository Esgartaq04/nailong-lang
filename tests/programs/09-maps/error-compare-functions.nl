nailong f() {
    1
}

nailong main() {
    print(%{1 => f} == %{1 => f})   // expect error: 6:21: cannot compare functions
}
