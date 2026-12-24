// Maps as keys and values, and the order between them.
nailong main() {
    let m = %{
        %{2 => 0} => "d",
        %{1 => 0, 2 => 0} => "c",
        %{1 => 1} => "b",
        %{1 => 0} => "a",
        %{} => "e",
        [%{}] => "f",
        ("x", nil) => "g"
    }
    print(m)   // expect: %{("x", nil) => "g", [%{}] => "f", %{} => "e", %{1 => 0} => "a", %{1 => 0, 2 => 0} => "c", %{1 => 1} => "b", %{2 => 0} => "d"}
    print(get(m, %{2 => 0, 1 => 0}))   // expect: c
    print(str(%{"a\n" => ["b"]}))   // expect: %{"a\n" => ["b"]}
    print(%{1 => %{2 => 3}} == %{1 => %{2 => 3}})   // expect: true
    print(%{1 => %{2 => 3}} == %{1 => %{2 => 4}})   // expect: false
}
