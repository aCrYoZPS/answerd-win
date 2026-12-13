# Screenshot bench

Measures how image size and JPEG quality affect answer accuracy and latency.

There are two independent sets of 36 questions (`set1`, `set2`), picked at random from the
question bank. Each set has `pages/q01.html … q36.html` and an `answers.txt` key
(`q01 3  # source №108`: option 3 is correct; the comment is the original question number).
In each set, every position 1–4 is correct exactly 9 times.

## 1. Take the screenshots (per set)

1. Open `bench/set1/pages/q01.html` in the browser, maximized, the same way you take real tests.
2. Press **Win+PrtScr**: Windows saves the full screen as a PNG in `Pictures\Screenshots`.
3. Click **Далее →** and repeat until `q36`.

Then copy the last 36 screenshots into `bench/set1/shots/` (for set 2, change `$set` below):

```powershell
$set = 'set1'
$ids = Get-Content "bench\$set\answers.txt" | ForEach-Object { ($_ -split '\s+')[0] }
$src = Join-Path ([Environment]::GetFolderPath('MyPictures')) 'Screenshots'
New-Item -ItemType Directory -Force "bench\$set\shots" | Out-Null
$files = Get-ChildItem "$src\*.png" | Sort-Object LastWriteTime | Select-Object -Last $ids.Count
for ($i = 0; $i -lt $ids.Count; $i++) { Copy-Item $files[$i].FullName "bench\$set\shots\$($ids[$i]).png" }
```

Open a couple of the copied files to check that each `qNN.png` shows "Вопрос NN из 36".

## 2. Run

```powershell
cargo run --release -- bench bench/set1/shots
cargo run --release -- bench bench/set2/shots
```

Use `--release`: in debug builds, resizing and JPEG encoding are much slower.
The answer key is read from `answers.txt` next to the `shots` folder.

Options (defaults shown):

```
--answers <shots_dir>/../answers.txt
--sizes 768,1024,1280,1568,1920      # max long side; 1920 = no downscale on a 1080p screen
--qualities 60,85
--reps 1                             # use 2-3 for more stable numbers
```

The default run sends 36 × 5 × 2 = 360 requests per set. Start with `--sizes 1024,1568 --qualities 85` for a quick first look.

## 3. Read the results

The summary has one row per size/quality pair: accuracy, errors, mean/median request time,
mean `prompt_tokens`, and mean payload size. Every individual request is saved in
`bench/setN/shots/results-<timestamp>.csv`.

Choose the smallest size whose accuracy equals the 1920 row on **both** sets, then set
`MAX_SIZE`/`QUALITY` in `src/main.rs`.
