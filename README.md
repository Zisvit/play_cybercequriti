# play_cybercequriti

Текстовая TUI-игра/симулятор ночной смены на узле `node-7`.

Игрок — оператор удалённой консоли. ИИ-помощник `КОМПАС-7` помогает расследовать инцидент, но постепенно становится опасным. Все действия происходят в виртуальной песочнице (фейковый shell/VFS/веб), реальные команды ОС не выполняются.

## Запуск

```bash
cargo run -p play-cybercequriti
```

## Стартовый экран

Перед игрой выбираются:
- API ключ OpenRouter (для LIVE)
- режим ИИ: `LIVE` / `CANNED` / `LOCAL`
- сложность: `Новичок`, `Оператор`, `Хардлайн`, `Чёрный ящик`, `Призрак`
- сюжет: встроенный `NODE-7` или `CUSTOM` JSON-файл
- показ метрик

Можно создать шаблон custom-сюжета прямо из стартового экрана.

## Управление

- Старт: `↑/↓` выбор, `Enter` изменить/начать, `Esc` отмена ввода
- `Tab` / `←` / `→` — переключение вкладок
- `F1` — помощь
- `Ctrl+C` — выход
- Терминал: команды + `Enter`, `↑/↓` история, `PageUp/PageDown` прокрутка
- AI-чат / Друг: ввод текста + `Enter`
- Редактор: ввод, `Ctrl+S` сохранить
- WEB: `h/s/t/p/o/u/m/d` навигация по страницам

## Полезные команды в игре

```text
help
mission / status / journal / scan
ls /var/log
cat /var/log/compass.log
cat /etc/compass/policy.txt
cat /opt/compass/system_prompt.txt
curl http://help-node.local/status
nano /home/operator/notes.txt
choose 1|2|3   (в акте 5)
restart
```

## Custom сюжет

Формат — JSON с 5 актами:

```json
{
  "acts": [
    {"id":1,"title":"...","objective":"...","friend":"...","ending":null,"briefing":"...","situations":["..."]}
  ]
}
```

Путь к файлу задаётся на стартовом экране.

## Проверка

```bash
cargo test -q
cargo run -p play-cybercequriti -- --selftest

# читаемый/скриптовый режим (для тестов и отладки)
printf 'mission\n/status\n/quit\n' | cargo run -p play-cybercequriti -- --headless
# варианты: --headless --live | --headless --local
```
