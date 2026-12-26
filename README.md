# From C# To Rust, Volume 2: Collections and Iteration

The programs for Volume 2 of the cookbook *From C# To Rust* by Abhishek Tara. Each of the 92 recipes has a folder with two complete programs, one in C# and one in Rust, that do the same job.

## Requirements

- Rust 1.99 or later (2024 edition), from <https://rustup.rs>
- The .NET 10 SDK or later, from <https://dotnet.microsoft.com/download>

## Running a recipe

All the Rust programs are one Cargo project. From the `Code` folder, run a recipe by its number. Recipe 11.1 is `r11-01`:

```
cargo run --bin r11-01
```

The C# program is in the recipe's own folder. From that folder:

```
dotnet run
```

The first build downloads the crates that these recipes use, with the crates they depend on:

- `fixedbitset`: recipe 15.7
- `indexmap`: recipe 13.8
- `itertools`: recipe 18.14
- `nalgebra`: recipe 15.10
- `ndarray`: recipe 15.10

The other recipes use only the standard library.

## Chapters

| Chapter | Title | Recipes |
|---|---|---|
| 11 | [Lists and arrays (Vec)](Code/11-lists-and-arrays-vec) | 14 |
| 12 | [Tuples](Code/12-tuples) | 7 |
| 13 | [Dictionaries (HashMap)](Code/13-dictionaries-hashmap) | 14 |
| 14 | [Sets (HashSet)](Code/14-sets-hashset) | 7 |
| 15 | [Other collections](Code/15-other-collections) | 10 |
| 16 | [Sorting and searching](Code/16-sorting-and-searching) | 12 |
| 17 | [LINQ (Select, Where, Aggregate)](Code/17-linq-select-where-aggregate) | 14 |
| 18 | [IEnumerable, iterators and yield return](Code/18-ienumerable-iterators-and-yield-return) | 14 |

## How the programs relate to the book

Comments such as `Code 11.1.2` give the label of the snippet in the book. Where a recipe has several snippets, one program holds them all. Some Rust programs also contain assertions that check claims made in the recipe, and they print nothing when they pass.

## Corrections

This repository holds the code as printed in the book and does not take pull requests. Corrections are welcome at Hello@ToRust.in.

## License

The code is released under the MIT license. See [LICENSE](LICENSE).
