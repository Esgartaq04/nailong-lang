nailong main() {
    let ages = %{"bo" => 7, "ana" => 31}
    print(%{})   // expect: %{}
    print(ages)   // expect: %{"ana" => 31, "bo" => 7}
    print(get(ages, "ana"))   // expect: 31
    print(get(ages, "cy"))   // expect: nil
    print(get(%{}, 1))   // expect: nil

    let more = put(ages, "cy", 5)
    let older = put(ages, "bo", 8)
    print(more)   // expect: %{"ana" => 31, "bo" => 7, "cy" => 5}
    print(older)   // expect: %{"ana" => 31, "bo" => 8}
    print(ages)   // expect: %{"ana" => 31, "bo" => 7}

    let twice = %{"a" => 1, "a" => 2}
    print(twice)   // expect: %{"a" => 2}
    print(len(twice))   // expect: 1
    print(len(%{}))   // expect: 0
    print(len(more))   // expect: 3

    print(%{1 => 2, 3 => 4} == %{3 => 4, 1 => 2})   // expect: true
    print(put(put(%{}, 2, "b"), 1, "a") == %{1 => "a", 2 => "b"})   // expect: true
    print(%{1 => 2} == %{1 => 3})   // expect: false
    print(%{1 => 2} == %{2 => 2})   // expect: false
    print(%{1 => 2} != %{1 => 2})   // expect: false

    let mixed = %{
        [2] => "j",
        "b" => "g",
        (1, 3) => "l",
        2 => "e",
        [1, 0] => "i",
        true => "c",
        (1, 2, 3) => "k",
        [] => "h",
        nil => "a",
        "a" => "f",
        (1, 2) => "m",
        -5 => "d",
        [1] => "n",
        false => "b"
    }
    print(mixed)   // expect: %{nil => "a", false => "b", true => "c", -5 => "d", 2 => "e", "a" => "f", "b" => "g", (1, 2) => "m", (1, 2, 3) => "k", (1, 3) => "l", [] => "h", [1] => "n", [1, 0] => "i", [2] => "j"}

    let keyed = %{(1, 2) => "tuple", [1, 2] => "list"}
    print(get(keyed, (1, 2)))   // expect: tuple
    print(get(keyed, [1, 2]))   // expect: list
    print(get(put(keyed, [3], "new"), [3]))   // expect: new
    print([%{"k" => [(1, "v")]}])   // expect: [%{"k" => [(1, "v")]}]

    print(10 % 3)   // expect: 1
    print(%{10 % 3 => 10 % 4})   // expect: %{1 => 2}

    print(%{10 => 1, 9 => 2})   // expect: %{9 => 2, 10 => 1}
    print(%{%{1 => 2} => "m", [2] => "l"})   // expect: %{[2] => "l", %{1 => 2} => "m"}
}
