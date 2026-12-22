passwords-app-name = Hasła
passwords-cli-help = enzim-passwords [--light | --dark] [--version | --check]\nOtwiera natywny menedżer. Import i eksport są dostępne tylko w interfejsie.
passwords-cli-check = Hasła · wewnętrzne sprawdzenie TOTP zakończone · brak dostępu do magistrali, sejfu i plików
passwords-cli-unsupported = Nieobsługiwana opcja. Wiersz poleceń nie przyjmuje plików ani rekordów.
passwords-cli-no-display = Hasła wymagają sesji graficznej. Brak dostępu do sejfu.
passwords-cli-no-dump = Nie można zabezpieczyć tego procesu. Brak dostępu do sejfu.
passwords-cli-panic = Hasła zostały nieoczekiwanie zamknięte.
passwords-cli-settings = Sprawdź prywatny katalog ustawień lub zamknij inne okno Haseł.
passwords-add-item = Dodaj element
passwords-share-login = Udostępnij login
passwords-new-login = Nowy login
passwords-edit-login = Edytuj login
passwords-new-key = Nowy klucz
passwords-edit-key = Edytuj klucz
passwords-new-note = Nowa bezpieczna notatka
passwords-edit-note = Edytuj bezpieczną notatkę
passwords-new-authenticator = Nowy uwierzytelniacz
passwords-edit-authenticator = Edytuj uwierzytelniacz
passwords-settings = Ustawienia
passwords-app-pin = PIN aplikacji
passwords-backup = Kopia zapasowa
passwords-import = Importuj
passwords-item = Element
passwords-delete-item = Usuń element
passwords-back = Wstecz
passwords-refresh-shared = Odśwież udostępnione loginy
passwords-settings-tools = Ustawienia, import i kopia zapasowa
passwords-lock-now = Zablokuj teraz (Ctrl+L)
passwords-share-copy-title = Udostępnić osobną kopię?
passwords-share-copy-description = Kopiuje witrynę, tytuł, konto i hasło do współdzielonego magazynu Login. Kody pozostają prywatne. Oryginał pozostaje osobny, a późniejsze zmiany nie są synchronizowane.
passwords-share-copy-browser = Domyślny profil Enzim Browser może używać udostępnionego loginu bez PIN-u aplikacji.
passwords-create-shared-copy = Utwórz udostępnioną kopię
passwords-cancel = Anuluj
passwords-delete-title = Usunąć ten element?
passwords-delete-shared = Usuwa ten login z Haseł i połączonej przeglądarki. Tej czynności nie można cofnąć.
passwords-delete-private = Element, w tym ewentualny klucz weryfikacyjny, zostanie usunięty z Login. Tej czynności nie można cofnąć.
passwords-delete = Usuń
passwords-settings-unavailable = Ustawienia niedostępne
passwords-settings-unavailable-advice = Sprawdź prywatny katalog ustawień. Nie zażądano żadnych rekordów.
passwords-welcome-back = Witaj ponownie
passwords-enter-pin-open = Wpisz PIN aplikacji, aby otworzyć Hasła.
passwords-locked = Hasła są zablokowane
passwords-locked-advice = Otwórz swój pierścień kluczy Login. Inne aplikacje z dostępem do pierścienia kluczy mogą również odczytać te elementy.
passwords-open = Otwórz
passwords-unlock-desktop = Odblokuj za pomocą pulpitu
passwords-try-again = Spróbuj ponownie
passwords-open-login = Otwórz Login
passwords-your-login-keyring = Twój pierścień kluczy Login
passwords-your-private-items = Twoje prywatne elementy
passwords-empty-description = Zapisuj hasła, klucze, notatki i kody weryfikacyjne w pierścieniu kluczy Login.
passwords-import-file = Importuj plik
passwords-search-items = Szukaj elementów
passwords-all-items = Wszystkie elementy
passwords-results = Wyniki
passwords-item-count = { $count }
passwords-new = Nowy
passwords-no-matches = Brak pasujących elementów. Spróbuj wpisać tytuł, konto lub witrynę.
passwords-shared-site = Udostępniony · { $site }
passwords-private-site = Prywatny · { $site }
passwords-saving-prompt = Co chcesz zapisać?
passwords-website-login = Login do witryny
passwords-shared-with-browser = Udostępniony w Enzim Browser
passwords-shared-unavailable-refresh = Udostępnione loginy są niedostępne. Odśwież listę główną.
passwords-private-login = Prywatny login
passwords-private-login-description = Tylko w Hasłach · opcjonalny kod
passwords-login = Login
passwords-login-description = Witryna, hasło i opcjonalny kod
passwords-key = Klucz
passwords-key-description = Token API lub licencja oprogramowania
passwords-secure-note = Bezpieczna notatka
passwords-note-description = Prywatny tekst w wielu wierszach
passwords-authenticator = Uwierzytelniacz
passwords-authenticator-description = Czasowe kody weryfikacyjne
passwords-title = Tytuł
passwords-title-hint = Nadaj nazwę
passwords-website-origin = Witryna · zapisuje źródło HTTPS
passwords-reference = Odniesienie
passwords-account = Konto
passwords-optional = Opcjonalnie
passwords-key-or-token = Klucz lub token
passwords-password = Hasło
passwords-generate-password = Wygeneruj hasło
passwords-generate-replacement = Wygeneruj zastępcze
passwords-note-editing = Notatka · widoczna podczas edycji
passwords-hide-note = Ukryj notatkę
passwords-note-editor-hint = Edytor pokazuje notatkę podczas pisania.
passwords-note-hidden = Notatka ukryta
passwords-write-note = Napisz notatkę
passwords-reveal-to-edit = Pokaż do edycji
passwords-shared-editor-note = Udostępniony domyślnemu profilowi Enzim Browser. PIN aplikacji nie blokuje dostępu przeglądarki Browser. Kody przechowuj w Uwierzytelniaczu.
passwords-setup-key = Klucz konfiguracji
passwords-verification-key-optional = Klucz weryfikacyjny · opcjonalny
passwords-code-hint = Kod przechowywany z loginem nie jest osobnym składnikiem. Kody odzyskiwania przechowuj gdzie indziej.
passwords-save-shared-login = Zapisz udostępniony login
passwords-save-to-login = Zapisz w Login
passwords-note = Notatka
passwords-hide = Ukryj
passwords-reveal = Pokaż
passwords-copy-30 = Kopiuj na 30 sekund
passwords-reopen-item = Otwórz ten element ponownie.
passwords-shared-browser = Udostępniony · Enzim Browser
passwords-edit = Edytuj
passwords-website = Witryna
passwords-copy-account = Kopiuj konto
passwords-verification-code = Kod weryfikacyjny
passwords-show-hide-code = Pokaż lub ukryj kod
passwords-copy-code = Kopiuj kod
passwords-code-seconds = { $seconds } s
passwords-code-details = { $algorithm } · { $digits ->
        [one] { $digits } cyfra
        [few] { $digits } cyfry
        [many] { $digits } cyfr
       *[other] { $digits } cyfry
    } · { $period ->
        [one] { $period } sekunda
        [few] { $period } sekundy
        [many] { $period } sekund
       *[other] { $period } sekundy
    }
passwords-shared-edit-note = Zmiany i usunięcia obowiązują w obu aplikacjach. PIN aplikacji nie blokuje dostępu przeglądarki Browser.
passwords-share-copy-action = Udostępnij osobną kopię…
passwords-login-keyring = Pierścień kluczy Login
passwords-login-keyring-description = Pulpit kontroluje dostęp i szyfrowanie danych w spoczynku. Używaj kolekcji Login chronionej hasłem.
passwords-pin-on = Włączony · zmień lub usuń
passwords-pin-off = Wyłączony · dodaj blokadę prywatności
passwords-import-description = Zaszyfrowana kopia zapasowa lub CSV loginów
passwords-encrypted-backup = Zaszyfrowana kopia zapasowa
passwords-backup-description = Tylko prywatne elementy · .enzpw
passwords-privacy = Prywatność
passwords-privacy-description = Blokuje po 2 minutach bezczynności. Widoczne wartości są ukrywane po utracie fokusu. Bezpieczne kopie wygasają po 30 sekundach, ale inne aplikacje mogą je zachować.
passwords-privacy-shared = Udostępnione loginy do witryn działają w połączonym domyślnym profilu przeglądarki. PIN aplikacji nie blokuje dostępu przeglądarki Browser. Kopie zapasowe zawierają tylko prywatne elementy.
passwords-privacy-private = Na tym pulpicie dostępne są tylko prywatne elementy.
passwords-remove-pin-title = Usunąć PIN aplikacji?
passwords-change-pin = Zmień PIN aplikacji
passwords-set-pin = Ustaw PIN aplikacji
passwords-pin-screen-only = Blokuje tylko ekran tej aplikacji. Nie szyfruje sejfu i nie uniemożliwia upoważnionej przeglądarce korzystania z udostępnionych loginów do witryn.
passwords-current-pin = Obecny PIN
passwords-remove-pin = Usuń PIN
passwords-new-pin = Nowy PIN
passwords-pin-digits = Od 6 do 12 cyfr
passwords-confirm-pin = Potwierdź PIN
passwords-save-pin = Zapisz PIN
passwords-save-backup-title = Zapisać zaszyfrowaną kopię zapasową?
passwords-backup-includes = { $count ->
        [one] Zawiera 1 prywatny element, w tym notatki, klucze i ziarna uwierzytelniacza. Udostępnione loginy do witryn i rekordy przeglądarki są wykluczone.
        [few] Zawiera { $count } prywatne elementy, w tym notatki, klucze i ziarna uwierzytelniacza. Udostępnione loginy do witryn i rekordy przeglądarki są wykluczone.
        [many] Zawiera { $count } prywatnych elementów, w tym notatki, klucze i ziarna uwierzytelniacza. Udostępnione loginy do witryn i rekordy przeglądarki są wykluczone.
       *[other] Zawiera { $count } prywatnego elementu, w tym notatki, klucze i ziarna uwierzytelniacza. Udostępnione loginy do witryn i rekordy przeglądarki są wykluczone.
    }
passwords-backup-password-warning = Bezpiecznie przechowuj osobne hasło kopii zapasowej. Ani logowanie do systemu, ani PIN aplikacji nie pozwala go odzyskać.
passwords-choose-new-file = Wybierz nowy plik…
passwords-export-description = Tylko prywatne elementy. Udostępnione loginy są wykluczone. Użyj osobnego hasła o długości co najmniej 14 znaków. Nie można go odzyskać.
passwords-backup-password = Hasło kopii zapasowej
passwords-confirm-password = Potwierdź hasło
passwords-review-backup = Przejrzyj kopię zapasową
passwords-review-import = Przejrzyj import
passwords-import-summary = { $added ->
        [one] { $added } nowy element
        [few] { $added } nowe elementy
        [many] { $added } nowych elementów
       *[other] { $added } nowego elementu
    } · { $skipped ->
        [one] { $skipped } pominięty element
        [few] { $skipped } pominięte elementy
        [many] { $skipped } pominiętych elementów
       *[other] { $skipped } pominiętego elementu
    }
    Dodaje tylko prywatne elementy. Żaden istniejący rekord nie jest zastępowany.
passwords-left-saved = Już zapisane: { $count }
passwords-left-differs = Już zapisane z innym hasłem: { $count }
passwords-left-address = Brak bezpiecznego adresu (https): { $count }
passwords-left-unusable = Brak hasła lub hasło nie do użycia: { $count }
passwords-left-details = Zaimportowane bez notatek, kodów i innych danych: { $count }
passwords-exported-title = Usunąć wyeksportowany plik?
passwords-exported-description = Loginy są zapisane, ale ten plik nadal zawiera hasła jako zwykły tekst.
passwords-exported-missed = Wiersze z niezaimportowanymi danymi: { $count }
passwords-keep-file = Zachowaj plik
passwords-delete-file = Usuń plik
passwords-deleting-file = Usuwanie pliku…
passwords-exported-deleted = Wyeksportowany plik został usunięty.
passwords-exported-kept = Nie udało się usunąć tego pliku. Usuń go w aplikacji Pliki.
passwords-add-logins = { $count ->
        [one] Dodaj { $count } login
        [few] Dodaj { $count } loginy
        [many] Dodaj { $count } loginów
       *[other] Dodaj { $count } loginu
    }
passwords-add-items = { $count ->
        [one] Dodaj { $count } element
        [few] Dodaj { $count } elementy
        [many] Dodaj { $count } elementów
       *[other] Dodaj { $count } elementu
    }
passwords-import-logins = Importuj loginy
passwords-restore-backup = Przywróć kopię zapasową
passwords-csv-exports = Działa z hasłami wyeksportowanymi z Chrome i Firefox.
passwords-restore-description = Wpisz oryginalne hasło kopii zapasowej. Nic nie zostanie zapisane przed twoim przeglądem.
passwords-preview-items = Podgląd elementów
passwords-web-sharing-unavailable = Udostępnianie witryn jest niedostępne na tym pulpicie.
passwords-reload-shared-first = Najpierw wczytaj ponownie udostępnione loginy.
passwords-saving-shared = Zapisywanie udostępnionego loginu…
passwords-refreshing-shared = Odświeżanie udostępnionych loginów…
passwords-opening-login = Otwieranie Login…
passwords-saving-login = Zapisywanie w Login…
passwords-shared-updated = Zaktualizowano udostępnione loginy.
passwords-saved-login = Zapisano w Login.
passwords-pin-updated = Zaktualizowano PIN aplikacji.
passwords-pin-removed = Usunięto PIN aplikacji.
passwords-backup-saved = Zapisano zaszyfrowaną kopię zapasową.
passwords-copied-30 = Skopiowano na maksymalnie 30 sekund. Inne aplikacje mogą zachować kopię.
passwords-clipboard-unavailable = Bezpieczny schowek jest niedostępny. Nic nie zostało wysłane do zwykłego schowka.
passwords-enter-digits = Wpisz od 6 do 12 cyfr.
passwords-checking-pin = Sprawdzanie PIN-u…
passwords-pin-check-unavailable = Sprawdzanie PIN-u jest niedostępne.
passwords-matching-pins = Wpisz zgodne PIN-y o długości od 6 do 12 cyfr.
passwords-settings-save-failed = Nie można zapisać prywatnych ustawień.
passwords-wait-next-code = Poczekaj na następny kod.
passwords-copying-securely = Bezpieczne kopiowanie…
passwords-checking-file = Sprawdzanie pliku…
passwords-file-read-failed = Nie udało się odczytać tego pliku.
passwords-same-backup-password = Wybierz dwa razy to samo hasło.
passwords-choosing-backup = Wybieranie pliku kopii zapasowej…
passwords-encryption-unavailable = Szyfrowanie jest niedostępne.
passwords-too-long = Zbyt długie. Użyj krótszej wartości.
passwords-generated = Wygenerowano hasło o długości 32 znaków.
passwords-reload-shared-list = Najpierw wczytaj ponownie udostępnione loginy z listy.
passwords-choose-file = Wybierz plik…
passwords-matching-backup-passwords = Użyj zgodnych haseł o długości co najmniej 14 znaków.
passwords-no-private-backup = Brak prywatnych elementów do kopii zapasowej. Udostępnione loginy nie są uwzględniane.
passwords-updating-pin = Aktualizowanie PIN-u…
passwords-invalid-document = To nie jest prawidłowy dokument Haseł.
passwords-randomness-unavailable = Bezpieczne generowanie liczb losowych jest niedostępne.
passwords-invalid-origin = Użyj pełnego adresu HTTPS bez danych logowania, zapytania i fragmentu.
passwords-title-account-limits = Wpisz tytuł o maksymalnie 96 bajtach i konto o maksymalnie 160 bajtach.
passwords-check-origin = Sprawdź źródło witryny.
passwords-enter-origin = Wpisz źródło HTTPS, np. https://example.org.
passwords-note-limit = Wpisz notatkę o maksymalnym rozmiarze 16 KiB.
passwords-add-totp-key = Dodaj klucz konfiguracji TOTP.
passwords-secret-limit = Wpisz hasło lub klucz o maksymalnym rozmiarze 4 KiB bez podziałów wierszy.
passwords-document-limit = Obsługiwane są tylko dokumenty Haseł v1 zawierające maksymalnie 5000 elementów.
passwords-item-exists = Ten element już istnieje. Zamiast tego go edytuj.
passwords-vault-limit = Ten sejf przekracza limit 4 MiB.
passwords-nothing-new = Brak nowych elementów do zaimportowania. Istniejące elementy pozostawiono bez zmian.
passwords-import-limit = Import przekroczyłby 5000 elementów.
passwords-invalid-totp = Użyj klucza konfiguracji Base32 lub URI otpauth://totp. Obsługiwane: SHA1/256/512, 6/8 cyfr, 30/60 s.
passwords-keyring-unavailable = Pierścień kluczy niedostępny
passwords-login-locked = Login jest zablokowany
passwords-access-denied = Nie przyznano dostępu
passwords-unsupported-keyring = Nieobsługiwany pierścień kluczy
passwords-vault-changed = Sejf został zmieniony
passwords-vault-open-failed = Nie można otworzyć tego sejfu
passwords-keyring-no-reply = Pierścień kluczy nie odpowiedział
passwords-keyring-missing-advice = Zaloguj się do sesji enzimOS z oo7 i spróbuj ponownie. Nie otwarto lokalnej kopii.
passwords-keyring-locked-advice = Użyj monitu pulpitu, aby odblokować Login. Hasła nigdy nie pytają o hasło systemowe.
passwords-keyring-denied-advice = Żądanie zostało anulowane lub odrzucone. Nie jest używany alternatywny magazyn.
passwords-keyring-unsupported-advice = Wymagane są istniejąca kolekcja Login i zaszyfrowana sesja Secret Service.
passwords-keyring-conflict-advice = Wczytaj ponownie, aby sprawdzić najnowszą zapisaną wersję. Sprzeczne rekordy nigdy nie są po cichu scalane.
passwords-keyring-damaged-advice = Nieoczekiwany element lub format danych. Nic nie zostanie zastąpione. Przed kontynuowaniem sprawdź pierścień kluczy.
passwords-keyring-timeout-advice = Otwórz ponownie, aby sprawdzić najnowszy zapisany stan przed kolejną zmianą.
passwords-invalid-backup = Błędne hasło kopii zapasowej, nieobsługiwany plik lub uszkodzona kopia.
passwords-invalid-csv = To nie jest plik haseł wyeksportowany z Chrome ani Firefox.
passwords-read-file-advice = Wybierz mały lokalny plik, którego jesteś właścicielem. Dowiązania i pliki specjalne są odrzucane.
passwords-write-file-advice = Wybierz nową nazwę pliku .enzpw w katalogu z prawem zapisu. Nic nie jest nadpisywane.
passwords-backup-password-length = Hasło kopii zapasowej musi mieć co najmniej 14 znaków.
passwords-flush-unconfirmed = Plik został zapisany, ale nie udało się potwierdzić zapisu na dysku.
passwords-file-chooser-unavailable = Wybór plików jest niedostępny. Sprawdź portal pulpitu.
passwords-backup-filter = Kopia zapasowa Haseł
passwords-save-encrypted-backup = Zapisz zaszyfrowaną kopię zapasową
passwords-review-backup-csv = Przejrzyj kopię zapasową lub CSV loginów
passwords-login-csv = CSV loginów
passwords-selection-cancelled = Anulowano wybór pliku.
passwords-csv-row-limit = Przejrzyj jednocześnie najwyżej 5000 wierszy loginów.
passwords-private-settings-unavailable = Prywatne ustawienia są niedostępne. Sprawdź uprawnienia katalogu i zamknij inne wystąpienia.
passwords-pin-not-accepted = PIN nie został zaakceptowany. Pięć nieudanych prób wstrzymuje dostęp na minutę.
passwords-key-derivation-failed = Nie udało się wyprowadzić bezpiecznego klucza.
passwords-too-many-attempts = Zbyt wiele prób. Poczekaj minutę i spróbuj ponownie.
passwords-use-digits = Użyj od 6 do 12 cyfr.
passwords-web-unavailable = Udostępnione loginy wymagają odblokowanej kolekcji Login oo7 i zaszyfrowanego dostępu. Nie użyto rozwiązania zastępczego.
passwords-web-invalid = Nieoczekiwany dokument loginów do witryn. Nie podjęto próby automatycznej naprawy.
passwords-web-stale = Udostępnione loginy zostały zmienione. Przed kontynuowaniem otwórz Hasła ponownie.
passwords-web-busy = Udostępnione loginy są zajęte lub niedostępne. Otwórz ponownie, aby sprawdzić zapisaną wersję.
passwords-web-field-limits = Użyj tytułu witryny, konta i jednowierszowego hasła (tytuł 96 bajtów, konto 160, hasło 4096).
passwords-web-exact-origin = Udostępnione loginy wymagają dokładnego źródła HTTPS.
passwords-web-duplicate = Ta sama witryna i konto już istnieją w Hasłach. Zamiast tego edytuj ten login.
passwords-web-limit = Udostępnione loginy do witryn przekraczają 512 KiB.
passwords-share-code-excluded = Można udostępnić tylko login do witryny bez dołączonego kodu.
passwords-draft-kept = Niezapisany element zostanie zachowany i wróci po odblokowaniu.
passwords-unsaved-title = Zapisać ten element?
passwords-unsaved-message = Jeśli go nie zapiszesz, wpisane dane zostaną utracone.
passwords-unsaved-locked = Odblokuj Hasła, aby zapisać ten element. Jeśli zamkniesz teraz, wpisane dane zostaną utracone.
