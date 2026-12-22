

# Project Structure

## Syntax
Rust uses 4 spaces instead of tab

## Macro 
Function and macro 
```rust
fn main() {
    println!("Hello, World!");
}
```
Macro consists of `!` , it's different to the function

## Build
Cargo is a package manager \
This is already installed if you used rustup for rustc installation.

```bash
$ cargo build # build only
$ cargo run # build and run
$ cargo check # only compile
$ cargo update # Update the dependencies
$ cargo docs --open # Open the local repository documentation
```

## Dependencies
`Cargo.toml`  follows semantic versioning

```toml
[package]
name = "guessing_game"
version = "0.1.0"
edition = "2024"

[dependencies]
rand = "0.10.5"
```

When external dependencies included, Cargo pull registry from [Creates.io](https://crates.io/) which is the open source registry over rust users.


# Ownership
The ownership is a policy set of memory management.

- Unmanaged Language: Explicit memory allocation / deallocation.
- Managed Language: Use Garbage Collector
- Rust: Use ownership.


Compiler introspect the ownership for memory management.

힙 영역은 포인터가 가리키는 곳을 찾는 과정으로 인해 access 속도가 느려진다, \
현대 프로세서는 메모리 내부를 이리저리 왔다 갔다 하는 작업이 적을 수록 속도가 빨라진다. \
힙에 있는 데이터들은 서로 멀리 떨어져 있어 프로세서가 계속해서 돌아다녀야 하기 때문이다.


- 코드 어디에서 힙의 어떤 데이터를 사용하는지 추적
- 힙 영역의 중복 데이터 최소화
- 쓰지 않는 데이터를 힙에서 정리해 영역 공간 확보 
이 모든게 소유권 운영 목적이다.

## Ownership Policy

- 러스트에서 각 값은 소유자(Owner)가 정해져있다.
- 한 값의 소유자는 동시에 여럿 존재할 수 없다.
- 소유자가 스코프 밖으로 벗어날 때, 값은 버려진다.

## Memory Allocation

### Reference
```rust
let str = "hello"; // literal, fixed size

let mut s = String::from("hello"); // Heap, 필요한 만큼 Heap 메모리 할당 요청

println!("{}", s);
// Scope 종료, s 는 더 이상 유효하지 않다.
```
String 타입은 힙에 메모리 할당을 하므로
1. 실행 중 메모리 할당자로부터 메모리를 요청해야 한다.
2. `String` 사용 종료 후 메모리 반납 방법이 필요하다.

Rust 는 GC 도 없고, free(해제) 함수도 개발자가 호출할 필요가 없다.

> Rust 는 변수가 자신이 소속된 스코프를 벗어나는 순간 메모리를 해제하는 방식 으로 해결했다.

`String` 사용한 메모리를 자연스레 해제하는 지점.
`s` 가 스코프 밖으로 벗어날 때, 러스트는 변수가 스코프 밖으로 벗어나면 `drop()` 라는 특별한 메소드 호출.
이 함수는 개발자가 메모리 해제코드를 작성해 넣을 수 있게 되있음.

```rust
let s1 = String::from("hello");
let s2 = s1;
println!("{}, world!", s1);
```

![Ownership Warning](/assets/ownership_warning.png)

얕은 복사와 비슷하지만 다르다. \
rust 에서는 기존 변수를 무효화 하기 때문에 얕은 복사가 아닌 이동 (move) 라고한다. \
앞선 코드는 `s1` 이 `s2` 로 이동되었다고 표현한다.

#### 왜 Move 를 만들었을까?
s1, s2 를 얕은 복사로하고 자동으로 s1, s2 모두 메모리 해제 (free) 함수를 호출하는 식으로 구현하면 \
Double Free (중복 해제) 에러가 발생한다. \
이는 메모리 안정성 버그 중 하나로 보안 취약 및 메모리 손상의 원인이다.

따라서 유효한 하나의 Reference 만 남기고 이전 값들은 가장 최신의 Reference 로 move 시켜버린다. \
최신 Reference 가 Scope 를 벗어날 때 자신의 메모리를 해제한다.

![s1_s2](/assets/s1_s2.svg)

### Primitive

컴파일 타임에 크기가 고정되는 타입 (Primitive) 는 모두 스택에 저장된다.

```rust
let x = 5;
let y = x;

println!("x = {}, y = {}", x, y);
```

Primitive 는 값의 복사 (Copy) 가 일어나므로 move 가 일어나지 않는다. \
러스트는 정수형 처럼 스택에 저장되는 타입에 달아 놓을 수 있는 `Copy` trait 가 있다. \
어떤 타입에 `Copy` trait 이 구현되 있다면, 이 타입 변수는 사용되어도 move 하지 않고 복사되고, 대입 연산 후에도 사용 가능하다.

그러나 타입 일부에 `Drop` trait 가 구현되면 `Copy` trait  을 어노테이션 할 수 없다.
즉, 스코프 밖으로 벗어날 때 특정 동작이 요구되는 타입에 `Copy` 어노테이션 추가시 컴파일 에러가 발생한다.

`Copy` trait 이 가능한 타입은 다음과 같다.
- primitive
- primitive 로만 구성된 튜플 e.g. `(i32, i32)` 가능, `(i32, String)` 불가능.


# Struct


#### Immutable or mutable overall
구조체의 일부만 mutable 로 변경하는 것은 불가능하다.
```rust
let user1 = Uesr {
    active: true,
    name: String::from("user one"),
    sign_in_count: 23
}

user1.sign_in_count = 24; // Cannot assign a new value to `field of immutable binding`

struct User {
    active: bool,
    name: String,
    sign_in_count: u64
}
```

## Rest `..` expression

```rust
let user2 = User {
    active: false,
    ..user1
};
println!("{}", user2.active);
```

이 구조체 업데이트 문법은 `=` 을 내부적으로 사용한다. 따라서 데이터 이동 (move) 이 발생한다. \
`user2` 생성 후에는 `user1` 을 더 이상 사용 할 수 없다. \
`user1` 의 username 필드의 `String` 이 `user2` 로 이동하기 때문이다

![Reference move](/assets/reference_move.png)

## Tuple struct
