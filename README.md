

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

## Assignment, parameter, return 
소유권 규칙
- Copy trait (i32, bool, char): 값을 복사하여 원본도 사용 가능 
- 그 외 (String, Vec 등) : 소유권 이동(move) 하고 원본은 사용 불가
- 힙에 데이터를 갖는 변수가 스코프를 벗어나면, 사전에 해당 데이터 해제 `drop()`
- move 된 변수는 스코프를 벗어나도 `drop()` 할게 없음

#### example code
```rust
fn main() {
    let s1 = gives_ownership(); // 함수 반환값을 s1 로 move
    let s2 = String::from("hello") // s2가 scope 내로 진입
    let s3 = takes_and_gives_back(s2); // 
} // drop() 호출로 s3, s1 정리. s2 는 진작에 takes_and_gives_back(s2) 호출에서 move 되어 drop 대상 아님

fn takes_and_gives_back(a_string: String) -> String { // a_string  스코프로 진입
    a_string // a_string 반환하며 호출자 함수로 이동(move)
}
```

## Reference and Borrow

|Rule | Solve|
|-----|--------|
|참조는 원본보다 오래 살 수 없다 | 해제된 메모리를 가리키는 Dangling pointer|
| `&T` (immutable reference) 는 다수 생성 가능, `&mut T` mutable reference 는 하나만 가능, `&T` 와 동시 생성 불가 | 읽는 값이 도중에 바뀌는 문제, Data Race|
|빌린 쪽은 값을 move 또는 drop 할 수 없다 | Double Free|

Q. Call by value 로 COPY 만하나? COPY 가 곧 borrow (대여) 인가?
A. Call by value 맞다. `&String` 은 `Copy` 타입이다. \
그러나 COPY 가 곧 borrow 를 의미하진 않는다. borrow 는 주소값에 컴파일러가 강제하는 규칙이 붙은 것이다.


#### Reference example
```rust
fn main() {
    let s1 = String::from("hello");
    let length = calculate_length(&s1);
}
fn calculate_length(s: &String) -> usize {
    s.len()
} // 스코프를 벗어나지만 소유하지 않으므로 drop() 할 것도 없다.
```

엠퍼센드 `&` 기호가 참조자를 나타낸다. \
소유권을 가져오지 않고 참조할 수 있게한다.

이처럼 참조자를 만드는 행위를 대여 (borrow) 라고한다.

`&`, `&mut` 참조를 만드는 행위가 곧 borrow 다.

#### mutable reference
가변 참조자는 최대 1개만 만들 수 있다.
```rust
let mut s = String::from("hello");
let r1 = &mut s; // 성공
let r2 = &mut s; // 실패
```

```error
eror[E0499]: cannot borrow `s` as mutable more than once at a time
r1 --- first mutable borrow occurs here
r2 = second mutable borrow occurs here
```

이 에러는 `s`를 가변으로 두 번 이상 빌려올 수 없기 때문에 코드가 유효하지 않다고 말해준다.

#### Why?
왜 mutable reference 는 1개로 제한했을까?

Data Race 를 방지하기 위함이다.
- 둘 이상 포인터가 동시에 같은 데이터에 접근한다.
- 포인터 중 하나 이상이 데이터 쓰기 작업을 시행한다.
- 데이터 접근 동기화 매커니즘이 없다.
이 3가지 조건을 만적하면 Data Race 가 발생할 수 있다. \
Data Race 는 정의하지 않은 동작을 일으키며, 런타임 추적 진단 및 수정이 어렵다. 

Rust 에서는 애초에 mutable reference 생성 개수를 1개로 제한함으로써 , Data Race 를 방지한다.

#### immutable + mutable

```rust
let s = String::from("Hello");
let s1 = &s;
let s2 = &s;
let s3 = &mut s3; // Problem, mutable borrow occurs here
```
![mutable immutable](/assets/immutable_mutable.png)

immutable reference 가 있는 동안 mutable reference 를 생성하는 것도 불가하다.

immutable reference 사용자 측에서는 중간에 값 변경을 예상하지 않기 때문이다. \
반면, 데이터를 읽기만 하는 기능으로는 다른 값에 영향을 주지 않으므로 여러 immutable reference 생성은 가능하다.

Reference 는 정의 지점에서 시작하여 마지막으로 사용된 부분까지 유효하다. \
다음 코드는 불변 참조자가 마지막으로 사용되는 `println!` 이후 가변 참조자 정의가 있으므로 컴파일 에러가 발생하지 않는다.

```rust
let mut s = String::from("hello");

let r1 = &s;
let r2 = &s;
println!("{} and {}", r1, r2);

let r3 = &mut s; // No problem
println!("{}", r3);
```
immutable `r1`, `r2` 스코프는 `println!` 함수에서 종료된다. \
`println!` 은 mutable reference 생성 전에 호출되고 스코프 종료되므로 문제가 없다.

러스트 컴파일러가 코드에 숨어있는 버그를 런타임이 아닌 컴파일 타임에 일찌감찌 찾아내어 \
어느 부분이 문제인지 정확히 집어주는 기능이다. 동시성 문제를 해결하기 위해 컴파일타임에 엄격한 제한을 건 설계다.


### Dangling Pointer
메모리를 가리키는 포인터가 남아있는 상황에서 일부 메모리를 해제하여 다른 객체가 할당받을 지도 모르는 메모리를 참조하게 된 포인터 

```rust
fn main() {
    let reference_to_nothing = dangle();
}

fn dangle() -> &String {
    let s = String::from("hello");
    &s
}
```

```error
This function's return type contains a borrowed value (`&String`). 
But there is no value for it to be borrowed from
```

`s` 는 `dangle` 함수에서 생성됐기 때문에, 함수가 종료될 때 할당 해제된다. \
하지만 코드에서는 `&s` 를 반환하려 했고 유효하지 않은 `String` 을 가리키는 참조자를 반환하는 행위라 에러가 발생한다.

![dangling](/assets/rust_dangle_stack_heap_addresses.svg)

drop 함수 내에서의 메모리 할당은
1. Heap 할당: `0x0100` 에 "hello" 생성
2. `s` 생성: stack `0xFFC0` 부터 ptr, len, cap 생성
3. 반환값 결정  `&s` 즉, `0xFFC0`
4. Heap `s` drop (`0x0100`) 해제
5. dangle 프레임 제거 (`0xFFC0`)
6. `main` 프레임으로 복귀 이 때 `0xFFF0` 이 `0xFFC0` 을 가리키고 이는 **dangling pointer** 

따라서 이런 경우엔 `String` 을 직접 반환해야한다.

> 왜 반환값을 먼저 결정할까? \
> `s` 를 먼저 drop 하면 `s.len()` 은 해제된 값을 읽게된다. \
> Rust 는 따라서 마지막 표현식 평가 -> 지역 변수 drop -> 호출자 복귀 순서로 정해져있다.

```rust
fn main() {
    let s2 = no_dangle();
}
fn no_dangle() -> String {
  let  s = String::from("hello");
  s
}
```

1. Heap 할당: `0x0100` 에 "hello" 생성
2. `s` 생성: stack `0xFFC0` 에 len, cap, ptr 생성
3. 반환값 결정(move) : `s` 의 세 값을 `main` 의 `s2` 자리(`0xFFE0`)
4. 지역 변수 drop: `s` 는 이미 move 되어 할 일 없음. `0x0100` 그대로
5. stack 프레임 제거: `0xFFC0` 자리 무효됨.
6. `main` 복귀: `s2` (`0xFFE0`) 이 `0x0100` 의 소유자
7. `main` 종료: `s2` drop -> 이 때 `0x0100` 해제.

소유권이 이동하고, 할당 해제되지도 않는다.

![no_dangling](/assets/rust_no_dangle_move_stack_heap_addresses.svg)


## Slice
슬라이스는 컬렉션 연속의 일련 요소에 대한 참조자로 **소유권이 없습니다**.

```rust
let s = String::from("hello world");

let hello = &s[0..5];
let world = &s[6..11];
```

![slice](/assets/slice.svg)

[starting_index .. ending_index] 는 end index 가 exclusive 입니다. \
즉, `[start, end)` 입니다.


### Why Slice
#### Before
비어있는 문자열에서 첫 단어 인덱스를 사용할 때 에러가 난다.
```rust
fn main() {
    let mut s = String::from("hello world");
    let word = first_word(&s); // word는 값 5를 받습니다
    s.clear(); // 이 코드는 String을 비워서 ""으로 만듭니다
    // 문자열은 더 이상 없습니다. word는 이제 전혀 유효하지 않습니다!
}

fn first_word(s: &String) -> usize {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i;
        }
    }

    s.len()
}
```

#### After
컴파일러가 `String` 을 가리키는 참조자의 유효함을 보증합니다.
```rust
fn main() {
    let mut s = String::from("hello world");
    let word = first_word(&s); // immutable borrow
    s.clear(); // mutable borrow
    println("the first word is: {}", word); // immutable borrow used
}
```

mutable, immutable reference 가 동시에 존재할 수 없으므로 컴파일 에러가 발생합니다.
컴파일 타임에 reference 오용을 미리 방지할 수 있습니다.


## 문자열 리터럴
```rust
let s = "Hello, world!";
```
`s` 는 바이너리 특정 지점을 가리키는 슬라이스다. \
문자열 슬라이스 타입은 `&str` 다. \
`&str` 은 immutable reference 다.


## Reference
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


## Primitive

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

## method
```rest
struct Rectangle {
    width: u32,
    height: u32
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
  }
```

메소드를 추가하는 방법은 `impl`  블록을 만드는 것이다. \
`area` 메소드 추가시 `rectangle: &Rectangle` 대신 `self` 를 사용한다.

`&self` 는 실제로는 `self: &Self` 를 줄인 것이다. \
`&self` 선택 이유는 immutable reference 사용으로 충분하기 때문이다.


### constructor

Rust 에는 `new` 키워드가 없다.

```rust
impl Rectangle {
    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size
        }
    }
}
```

`square` 라는 생성자를 정의했다.  \
반환 타입 및 함수 본문의 `Self` 키워드는 `impl` 키워드 뒤에 적혀있는 타입 `Rectangle` 을 의미한다

함수 호출 방법은 `Rectangle::square(3)`  처럼 구조체명에 `::` 를 붙여 호출한다.

> 위 `sqaure`는 딱 정적 팩토리 메소드라고 보면된다.

# Enum
```rust
enum IpAddr {
    V4(u8, u8, u8, u8),
    V6(String)
}

let home = IpAddr::V4(127,0,0,1);
let loopback = IpAddr::V6(String::from("::1"));
```
열거형의 각 베리언트에 데이터타입을 추가하여 생성자를 자동 정의할 수 있다.

열거형이 구조체와 다른 점은 모든 베리언트가 `Message` 타입으로 묶인다는 것이다.

## Why design
Rust 는 왜 enum 을 이렇게 유연하게 설계 했을까?

### (1) 유효한 생성자 강제
```java
class Payment {
  String status;
  Instant paidAt;
  // 성공이라도 failReason 있는 조합 가능
  String failReason;
}
```

```rust
enum Payment {
    Pending,
    Paid { paid_at: u64 },
    Failed { reason: String },
}
```
enum 에 베리언트별로 서로 다른 생성자를 정의하여 유효한 객체 생성을 강제

### (2) null 과 예외처리 강제
```rust
enum Option<T> { None, Some(T) } // 지옥의 null 박멸
enum Result<T, E> { OK(T), Err(E) } // 지옥의 예외 박멸
```
`match` 키워드와 함께 사용하여 모든 경우를 강제하니 NPE, 처리하지 않은 에러를 컴파일 단계에서 잡는다.

## match
```rust
    let dice_roll = 9;
    match dice_roll {
        3 => println!("add fancy hat"),
        7 => println!("remove fancy hat"),
        // other => println!("move player: {}", other),
    }
```
`match` 는 하나라도 조건을 빼먹으면 컴파일 에러를 낸다.

![match](/assets/non_exhaustive.png)

값 바인딩이 필요하지 않다면 `_` 를 사용할 수 있다. \
```rust
    let dice_roll = 9;
    match dice_roll {
        3 => add_fancy_hat(),
        7 => remove_fancy_hat(),
        _ => reroll(),
    }
```

### if let
`if let` 은 하나의 패턴만 매칭시키고 나머지는 무시하도록 하는 Syntactic Sugar 기법이다. 

```rust
let mut count = 0;
match coin {
    Coin::Quarter(state) => println!("State quarter from {:?}!", state),
    _ => count += 1,
}
```
단 하나의 패턴만 검사하기 때문에 모든 조건에 대한 엄격한 검사는 생략된다. \
왠만하면 `enum` + `match` 를 우선 사용하라. 컴파일러가 안전성을 보장한다.

또는 `if let ~ eles` 도 사용 가능하다.

```rust
let mut count = 0;
if let Coin::Quarter(state) = coin {
    println!("State quarter from {:?}!", state);
} else {
    count += 1;
}
```

#### 실전 사례
`Option`, `Result` 에서 한 쪽만 처리할 때 자주 사용한다.

```rust
// user 값이 있을 때만 
if let Some(user) = users.get(&id) {
    println!("{}", user.name);
}
// 실패했을 때만
if let Err(e) = send(&record) {
    eprintln!("send failed: {e}");
}
```
