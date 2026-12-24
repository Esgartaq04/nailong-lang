// A line ending in `<-` carries on, and a chain is reported at its first `<-`.
nailong shout() {
    print("ran")
}

nailong main() {
    print("before")   // expect: before
    let sent = shout() <-   // expect error: 8:24: dragons arrive in stage 2
        shout() <-
        shout()
}
