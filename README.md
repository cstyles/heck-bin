# heck

A tool for converting strings to other cases.

## Installation

Clone this repository, `cd` into the repository, and run the following command:

```shell
cargo install --path .
```

## Usage

Pipe your text in via stdin:

```shell
$ echo -n hello world | heck snake
hello_world
```

Or as a command line argument:

```shell
$ heck snake 'hello world'
hello_world
```
