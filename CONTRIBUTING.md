# Pawser katkı rehberi

**Git ve GitHub'da İngilizce kullan.** Dal adlarını, commit başlıklarını ve açıklamalarını, PR ve issue metinlerini, yorumları ve kod incelemelerini İngilizce yaz. Proje belgeleri ve kullanıcıyla yapılan teknik görüşmeler Türkçe kalır.

## Commit

Birbiriyle ilişkili değişiklikleri aynı commit'te topla. Başlık için Conventional Commits biçimini kullan. Kapsam isteğe bağlıdır. Değişikliği İngilizce emir kipiyle ve kısa bir fiille anlat.

```text
feat(core): add idle and sleep transitions
fix(kwin): restore tracking after the screen unlocks
test(x11): cover pointer movement across displays
docs: document the contribution workflow
```

Gerekirse boş satırdan sonra değişikliğin nedenini açıkla. İlgili [iş kimliğini](BACKLOGS.md) veya GitHub issue numarasını en sona ekleyebilirsin.

```text
fix(core): clear drag state when the pointer disconnects

A disconnect can prevent the release event from reaching the engine.
Reset the pressed buttons so Mochi can resume walking.

Refs: PW-009
```

## Dal ve push

Dal adlarında küçük harfli İngilizce sözcükler ve kısa çizgi kullan. Örneğin `feat/pw-001-core-workspace` veya `fix/kwin-resume-tracking`.

Push için ayrı bir mesaj yazılmaz. Uzak depoya dal adı ve mevcut commit'ler gönderilir. Önce hedef depoyu, etkin dalı ve gönderilecek değişiklikleri kontrol et. Aşağıdaki örnek, `origin` tanımlıysa ve gönderilecek dalda en az bir commit varsa kullanılabilir.

```sh
git remote -v
git status --short --branch
git log -1 --oneline
git push --set-upstream origin HEAD
```

Yayınlanmış geçmişi zorla değiştirmekten kaçın. Bir PR'ı güncellemek için aynı dala yeni commit'ler gönder.

## Pull request

Başlığı commit örneklerindeki gibi İngilizce yaz. Açıklamada kullanıcıya etkisini, doğrulanan davranışı ve sınanmayan ortamları belirt. [Test planındaki](docs/TESTING.md) kimlikleri kullanabilirsin.

Örnek başlık — `fix(kwin): resume tracking after unlocking the desktop`

```markdown
## Summary
Explain what changed and why it matters to users.

## Verification
- Environment and session type
- Checks run and observed results
- Checks not run and why

## Related work
Link the relevant issue or backlog item.
```

Birleştirme ilgili GitHub issue'sunu tamamen çözecekse `Closes #42`, yalnızca bağlantı kurmak için `Refs #42` kullan. `PW-009` gibi proje görevlerini kendi kimliğiyle belirt. Squash veya merge sırasında oluşacak commit mesajını da İngilizce kontrol et.

## Issue

Önce benzer bir bildirim olup olmadığını kontrol et. Başlıkta sorunu veya istediğin davranışı açıkça belirt. Günlük ve ekran görüntülerinden kişisel bilgileri çıkar.

### Hata bildirimi

Örnek başlık — `Mochi stops following the pointer after unlocking KDE Plasma`

```markdown
## Environment
- Pawser version or commit
- Distribution and desktop version
- Session type (X11 or Wayland)
- Display layout and scaling, if relevant

## Steps to reproduce
1. Describe the starting state.
2. List the actions that trigger the issue.

## Expected behavior
What should happen?

## Actual behavior
What happened, and how often?
```

### Özellik önerisi

Örnek başlık — `Allow users to pause Mochi with a keyboard shortcut`

```markdown
## Problem
Who encounters this problem, and when?

## Proposed behavior
Describe the user experience.

## Acceptance criteria
- List the observable outcomes that would solve the problem.
```
