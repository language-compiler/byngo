program NestedIfTest

function main() {
    let x = 10

    if x == 10 {
        if x == 10 {
            print(42)
        } else {
            print(20)
        }
    } else {
        print(30)
    }
}
