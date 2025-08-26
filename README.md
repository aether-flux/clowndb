# ClownDB - The Database that's Not Really a Database
[ DO NOT USE THIS DB. USE IT AT YOUR OWN RISK. (don't worry it doesn't have any virus :) it's worse) ]

Introducing 🤡 **Clown DB** 🤡, a database built purely for the jokes of it.

### The Problem
**ClownDB**. **ClownDB** is the *problem*.

### The Solution
There is **no solution**, only an eternal curse and agony awaits you.

ClownDB is not just a database. It's a curse. And your bloodline needs to be deemed worthy if you wish to fight this curse.

## Installation
To install **ClownDB** on your machine, run one of the following commands as per your requirements.

#### Linux:
```bash
curl -fsSL https://raw.githubusercontent.com/aether-flux/clowndb/main/scripts/linux/install.sh | bash
```

#### Windows:
```bash
curl -L https://raw.githubusercontent.com/aether-flux/clowndb/main/scripts/windows/install.bat -o install.bat && install.bat
```

## Manual
To manually run the program, follow these steps:
```bash
git clone https://github.com/aether-flux/clowndb
cd clowndb
cargo run
```

## Usage
After installation, the command to run should be `clowndb`.

To run queries in ClownDB, it provides its own query language.

### CQL
Introducing the great `CQL` - the `Clown Query Language`. (It's case-insensitive)

#### `GIMME`
This is the equivalent of a SELECT query. It's syntax is as follows:
```sql
> [YO|PLS|PLEASE] GIMME [fields|*] FROM [table] [WHERE condition] [ASAP]
```

Example queries:
```sql
> YO GIMME userid, name FROM USERS
> PLS GIMME * FROM STUDENTS WHERE "1" = "Adam" ASAP
```

#### `SHOVE`
This is the equivalent of an INSERT query. It's syntax is as follows:
```sql
> [YO|PLS|PLEASE] SHOVE INTO [table] DATA (v1, v2) [ASAP]
```

Example queries:
```sql
> YO SHOVE INTO USERS DATA ("1", "adam123") ASAP
> PLEASE SHOVE INTO CITIES DATA ("Kolkata", "good")
```

#### `YEET`
This is the equivalent of a DELETE query. It's syntax is as follows:
```sql
> [YO|PLS|PLEASE] YEET FROM [table] [WHERE condition] [ASAP]
```

Example queries:
```sql
> YO YEET FROM USERS
> YO YEET FROM CITIES WHERE "Mumbai" = "good" ASAP
```

## Features
Here's the fun part.

### The Query Language - CQL (Clown Query Language)
- Cursed syntax (`GIMME` for select, `SHOVE` for insert, `YEET` for delete).
- Must add a "YO", "PLS" or "PLEASE" at the start of every query, because you don't wanna be rude to ClownDB.
- If it's not urgent, then it takes its time comfortably. So, use "ASAP" at the end of your query, without which it will take 10-15 seconds to run the query "just because it feels like it".
- Conditions are 'technically' supported, but nothing other than "=" works. This is primarily because, well, this database only stores strings.
- Speaking of database. The syntax requires you to specify table and column names in queries, but no matter what values you put in there, the result is always the same. This is because, ClownDB is not even a DB, its just an in-memory key-value store.
- In the `SHOVE` query, you can add as many data items as you wish, but it must be an even number, and only the last two values will be stored as key-value.

### CLI/UX
- Pretends to be a valid database, showing banners and details like server and connection ID.
- **Scary clown ASCII**.
- It can sometimes just repeat your query, or think the query feels fishy, or sometimes just not feel like it, and not execute the query. Reason? "Just because".
- Randomly gives warnings. Even errors. But don't worry, it keeps executing your query.
- Shows random values for number of rows affected and time it took to execute the query.

### Bloodline Check
- If you want to use **ClownDB**, your bloodline must possess strength enough to fight the curse it comes with.
- If it deems your bloodline unworthy, you won't be able to run ClownDB.
- (BTW, the value is persisted in a file in your OS's config directory, named `.clown`, and it contains one singular digit, 0 or 1.)

## Tech Talks
Now, let's go deep into the technical part of this, for the nerds like me out there.

- This was my first time implementing a Lexer, a Parser, get an AST (although a very noob one), and use the AST to execute queries.
- The **bloodline check** is done by getting your PC's username, then hashing it through SHA256, and then deciding true/false if the hash is even/odd. It then stores the result as 1/0 (true/false) in a file `.clown` in your OS's config directory.
- Heavily uses random data, because more chaos = more cursed.
- This project is nothing more than a real-life application of `free will`.

## License
MIT

