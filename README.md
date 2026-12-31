<img src="croakhop.png" alt="croakhop banner" width="700">

# CroakHop
I know, so original :p
Stack based 2D esoteric programming language where a frog hops across a lilypad grid, croaking out values. Inspired by grid based programming languages like Befunge. Executes the instruction on the grid it lands on.  

Frog has direction, velocity, and own stack of values (aka flies :p). Depending on the instruciton, could change direction, accelerate, manipulate stack, or output.

Read [LANGUAGE_SPEC.md](./LANGUAGE_SPEC.md) to see language specifications.

### Tech Stack
 - Written entirely in rust with cargo build system and package management.
 - Rust standard library ig?

### Journey
This was one of my first projects ever in Rust! Came from a cpp background, its different and cool :3. Learned a lot of rust syntax and variables, as well as features of Rust's standard library.

### Running
#### Releases
Go to [releases page](https://github.com/abluefroggo/croakHop/releases/tag/croakhop_prerelease), and download the croakhop_core file! 
then make executable:
``` bash
chmod +x croakhop_core
```
then run! see CLI options section below.

no dependencies.
Currently only available for MacOS Apple Silicon :c

#### Self compile
or you could complile yourself!
``` bash
git clone https://github.com/abluefroggo/croakHop
cd croakhop/croakhop-core
cargo build --release
```

Example program: [hello world](croakHop-core/helloworld.frog)

### Demo
[Demo video](https://www.youtube.com/watch?v=Ad2f1jOO7U4)

### CLI options
{filename}.frog - path to the croakhop source file  
steps_limit - max amount of execution steps, defaults to 100  
`--verbose` - print frog position and velocity during execution  
`--debug` - launches interactive cli debugger  

for example,
``` bash
cargo run -- hello.frog 500 --verbose
#or
./croakhop_core hello.frog 500 --verbose
```

### Features
 - 2d grid
 - stack
 - dynamic movement
 - wall bouncing
 - mutable instructions
 - ascii output
 - execution history
 - small interactive cli debugger :DDD (with s/step, r/run, u/undo, q/quit)

ദ്ദി(˵ •̀ ᴗ - ˵ ) ✧  

Read [TODO.md](./TODO.md) to see what im working on.
