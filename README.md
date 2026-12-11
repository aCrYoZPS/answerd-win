# answerd-win
Вдохновлено https://github.com/KostyaXmen/answerd

Быстрый ответ на тестовые вопросы с вариантами ответа, копируете текст (или делаете скрин), процесс делает запрос в 
DeepSeek (или любой OpenAI-compatible LLM) и выводит ответ в трей.

## Установка

Можно запускать из корня проекта через `cargo`
```bash
cargo run --release
```

Либо просто запустить .exe, если не хотите ставить тулчейн (в папке с приложением должны быть `/icons` и `.env`)
```bash
answerd-win.exe
```
(subject to change)

## Вывод ответа
Ответ выводится в трей (пример на картинке)

![example screenshot](media/tray_screenshot.png "Visual example")

Каждый из квадратиков означает один из вариантов ответа, например 1, 2 и 3 выглядит как:

![123 example](icons/123.png "1 2 and 3")

А 3 и 4 как:

![34 example](icons/34.png "3 and 4")

## Бенчмарки
Не знаю, пока не проверял
