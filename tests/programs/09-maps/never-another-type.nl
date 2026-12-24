nailong f() {
    1
}

nailong main() {
    print(%{} == [])   // expect: false
    print(%{} == nil)   // expect: false
    print(%{1 => 2} == (1, 2))   // expect: false
    print(%{1 => f} == 1)   // expect: false
    print(%{1 => f} == %{})   // expect: false
    print(%{1 => f} != %{2 => f})   // expect: true
}
