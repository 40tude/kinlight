// Rust guideline compliant 2026-11-30
//! CSV import: the cases of the test plan, `docs/archive/csv_import.md`. FAKE DATA ONLY.

use kinlight_core::{
    BeneficiaryId, Columns, CsvTable, Entry, Field, ImportPlan, LeftOut, MAX_CSV_BYTES,
    MAX_ENTRIES, MAX_LOGIN_CHARS, MAX_NOTES_CHARS, MAX_PASSWORD_CHARS, MAX_PROCEDURE_CHARS,
    MAX_TITLE_CHARS, MAX_URL_CHARS, OwnerVault, Passphrase, PersonName, Reason, Unlocked, Vault,
};

const OWNER: &str = "CHERRY-MOUNTAIN-LAMP-VIOLIN-OCEAN-TIGER";
const BOB: &str = "BICYCLE-CLOUD-TOAST-CASTLE-GIRAFFE-RIVER";
const ANNA: &str = "ABANDON-ABILITY-ABLE-ABOUT-ABOVE-ABSENT";

const HEADER: &str = "title,url,login,password,notes\n";

fn owner() -> OwnerVault {
    let name = PersonName::new("Fake", "Person").unwrap();
    OwnerVault::create(name, &Passphrase::new(OWNER)).unwrap()
}

/// Adds a person. Call it while the vault has no entry: saving would refuse one that nobody sees.
fn invite(owner: &mut OwnerVault, first: &str, passphrase: &str) -> BeneficiaryId {
    let name = PersonName::new(first, "Sample").unwrap();
    let vault = saved(owner);
    let invitation = vault.invite(&Passphrase::new(passphrase)).unwrap();
    owner.add_beneficiary(name, invitation.code()).unwrap()
}

fn saved(owner: &mut OwnerVault) -> Vault {
    owner.save("20261226_100000".parse().unwrap()).unwrap()
}

fn table(file: &str) -> CsvTable {
    CsvTable::parse(file.as_bytes()).unwrap()
}

fn plan(owner: &OwnerVault, file: &str) -> ImportPlan {
    let table = table(file);
    owner.plan_import(&table, &Columns::guess(&table))
}

fn import(owner: &mut OwnerVault, file: &str, visible_to: &[BeneficiaryId]) {
    let plan = plan(owner, file);
    owner.import(plan, visible_to).unwrap();
}

fn entries(owner: &OwnerVault) -> Vec<Entry> {
    owner.entries().map(|(_, entry)| entry.clone()).collect()
}

fn planned(plan: &ImportPlan) -> Vec<Entry> {
    plan.added().iter().map(|new| new.entry().clone()).collect()
}

fn titles(owner: &OwnerVault, person: &BeneficiaryId) -> Vec<String> {
    let seen = owner.view_as(person).unwrap();
    seen.map(|(_, entry)| entry.title.clone()).collect()
}

fn refusal(file: &[u8]) -> kinlight_core::Error {
    CsvTable::parse(file).unwrap_err()
}

// Reading the file

#[test]
fn r1_the_three_separators_give_the_same_entries() {
    let comma = "title,login,password\nBank,mary,SAMPLE-1\n";
    let expected = planned(&plan(&owner(), comma));
    for separator in [";", "\t"] {
        let other = comma.replace(',', separator);
        assert!(planned(&plan(&owner(), &other)) == expected);
    }
}

#[test]
fn r2_accents_are_kept_with_and_without_a_bom() {
    for bom in ["", "\u{feff}"] {
        let found = planned(&plan(
            &owner(),
            &format!("{bom}title,login\nÉléctricité,zoé\n"),
        ));
        assert_eq!(found[0].title, "Éléctricité");
        assert_eq!(found[0].login, "zoé");
    }
}

#[test]
fn r3_another_encoding_is_refused() {
    let windows_1252 = b"title,login\nCaf\xe9,mary\n";
    let utf_16 = b"\xff\xfet\0i\0t\0l\0e\0";
    for file in [&windows_1252[..], &utf_16[..]] {
        assert!(refusal(file).is_csv_not_utf8());
    }
}

#[test]
fn r4_quoted_values_are_kept_as_written() {
    let file = "title,notes\n\"Bank, main\",\"say \"\"hello\"\"; then\nwait\"\n";
    let found = planned(&plan(&owner(), file));
    assert_eq!(found[0].title, "Bank, main");
    assert_eq!(found[0].notes, "say \"hello\"; then\nwait");
}

#[test]
fn r5_line_ends_do_not_matter() {
    let lf = "title,notes\nBank,\"a\nb\"\nShop,c";
    let crlf = lf.replace('\n', "\r\n");
    assert!(planned(&plan(&owner(), lf)) == planned(&plan(&owner(), &crlf)));
}

#[test]
fn r6_a_quote_never_closed_refuses_the_file_with_its_line() {
    let file = "title,password\nBank,SAMPLE-1\n\nShop,\"SAMPLE-2\nMail,SAMPLE-3\n";
    let error = refusal(file.as_bytes());
    assert!(error.is_csv_unclosed_quote());
    assert_eq!(error.csv_line(), Some(4));
}

#[test]
fn r7_a_binary_file_is_refused() {
    assert!(refusal(b"PK\x03\x04\0\0\0").is_csv_not_text());
}

#[test]
fn r8_a_file_above_the_limit_is_refused() {
    let file = vec![b'a'; MAX_CSV_BYTES + 1];
    assert!(refusal(&file).is_csv_too_large());
}

#[test]
fn r9_the_first_line_can_be_an_entry() {
    let table = table("Bank,mary\n");
    let columns = Columns {
        no_names_line: true,
        title: Some(0),
        login: Some(1),
        ..Columns::default()
    };
    let plan = owner().plan_import(&table, &columns);
    assert_eq!(plan.lines_read(), 1);
    assert_eq!(planned(&plan)[0].title, "Bank");
}

// Columns

#[test]
fn r10_the_columns_of_the_browsers_are_guessed() {
    // Names to check on real exports, see "To check" in the design.
    let chrome = "name,url,username,password,note";
    let firefox = "url,username,password,httpRealm,formActionOrigin,guid";
    let bitwarden = "folder,favorite,type,name,notes,fields,reprompt,login_uri,login_username,login_password,login_totp";
    let guessed = |names: &str| Columns::guess(&table(names));

    let found = guessed(chrome);
    assert_eq!(
        [
            found.title,
            found.url,
            found.login,
            found.password,
            found.notes
        ],
        [Some(0), Some(1), Some(2), Some(3), Some(4)]
    );
    let found = guessed(firefox);
    assert_eq!(
        [found.title, found.url, found.login, found.password],
        [None, Some(0), Some(1), Some(2)]
    );
    let found = guessed(bitwarden);
    assert_eq!(
        [
            found.title,
            found.url,
            found.login,
            found.password,
            found.notes
        ],
        [Some(3), Some(7), Some(8), Some(9), Some(4)]
    );
}

#[test]
fn r11_unknown_names_are_left_to_the_owner() {
    let table = table("site,user,secret\nexample.com,mary,SAMPLE-1\n");
    let guessed = Columns::guess(&table);
    assert!(guessed == Columns::default());
    let chosen = Columns {
        url: Some(0),
        login: Some(1),
        password: Some(2),
        ..guessed
    };
    let plan = owner().plan_import(&table, &chosen);
    assert_eq!(planned(&plan)[0].password, "SAMPLE-1");
}

#[test]
fn r12_the_ticked_columns_go_to_the_notes() {
    let table = table("title,notes,contract,phone,favorite\nCar,old,4521,,1\n");
    let columns = Columns {
        extra: vec![2, 3],
        ..Columns::guess(&table)
    };
    let plan = owner().plan_import(&table, &columns);
    assert_eq!(planned(&plan)[0].notes, "old\ncontract: 4521");
    assert_eq!(plan.columns_left_out(), [4]);
}

#[test]
fn r13_a_file_without_a_password_column_is_imported() {
    let found = planned(&plan(&owner(), "title,notes\nSafe,At the bank\n"));
    assert_eq!(found[0].notes, "At the bank");
    assert!(found[0].password.is_empty());
}

#[test]
fn r14_without_a_title_the_site_of_the_address_is_the_title() {
    let file = "url\nhttps://login.live.com/x?y=1\nandroid://abc==@com.example.app/\n192.168.1.1\n";
    let found = planned(&plan(&owner(), file));
    let titles: Vec<_> = found.iter().map(|e| e.title.as_str()).collect();
    assert_eq!(titles, ["login.live.com", "com.example.app", "192.168.1.1"]);
}

#[test]
fn r15_a_procedure_keeps_its_steps() {
    let file = "title,procedure\nBank,\"Call\r\nAsk\"\n";
    assert_eq!(planned(&plan(&owner(), file))[0].procedure, "Call\nAsk");
}

#[test]
fn r16_values_are_kept_letter_for_letter() {
    let file = "title,login,password,notes\n0042, =1+1 , SAMPLE ,<img src=x>\n";
    let found = planned(&plan(&owner(), file));
    let entry = &found[0];
    assert_eq!(
        [&entry.title, &entry.login, &entry.password, &entry.notes],
        ["0042", " =1+1 ", " SAMPLE ", "<img src=x>"]
    );
}

// What is already there

#[test]
fn r17_the_same_file_twice_adds_nothing() {
    let file = format!("{HEADER}Bank,bank.example,mary,SAMPLE-1,n\nSafe,,,,\n");
    let mut owner = owner();
    import(&mut owner, &file, &[]);
    let second = plan(&owner, &file);
    assert_eq!((second.added().len(), second.already()), (0, 2));
}

#[test]
fn r18_an_entry_completed_by_hand_is_not_added_again() {
    let file = format!("{HEADER}Amazon,amazon.example,mary,SAMPLE-1,\n");
    let mut owner = owner();
    import(&mut owner, &file, &[]);
    let (id, mut entry) = {
        let (id, entry) = owner.entries().next().unwrap();
        (id.clone(), entry.clone())
    };
    entry.procedure = "Call".into();
    entry.notes = "written by hand".into();
    owner.update_entry(&id, entry).unwrap();
    assert_eq!(plan(&owner, &file).already(), 1);
}

#[test]
fn r19_four_identical_lines_give_one_entry() {
    let file = format!("{HEADER}{}", "G,g.example,mary,SAMPLE-1,\n".repeat(4));
    let plan = plan(&owner(), &file);
    assert_eq!(
        (plan.lines_read(), plan.added().len(), plan.already()),
        (4, 1, 3)
    );
    assert!(!plan.added()[0].has_twin());
}

#[test]
fn r20_another_contract_at_the_same_address_is_added() {
    let mut owner = owner();
    let car = format!("{HEADER}Insurance,maif.example,mary,SAMPLE-1,car 1\n");
    import(&mut owner, &car, &[]);
    import(&mut owner, &car.replace("car 1", "bike 2"), &[]);
    assert_eq!(owner.entries().len(), 2);
}

#[test]
fn r21_and_r26_a_new_password_is_added_and_named_and_nothing_changes() {
    let mut owner = owner();
    let old = format!("{HEADER}Amazon,amazon.example,mary,SAMPLE-1,\n");
    import(&mut owner, &old, &[]);
    let before = entries(&owner);

    let new = old.replace("SAMPLE-1", "SAMPLE-2");
    assert!(plan(&owner, &new).added()[0].has_twin());
    import(&mut owner, &new, &[]);
    let after = entries(&owner);
    assert_eq!(after.len(), 2);
    assert!(after[0] == before[0]);
}

#[test]
fn both_new_lines_of_a_pair_are_named() {
    let file = format!("{HEADER}A,a.example,mary,SAMPLE-1,\nA,a.example,mary,SAMPLE-2,\n");
    let plan = plan(&owner(), &file);
    assert!(plan.added().iter().all(|new| new.has_twin()));
}

#[test]
fn r22_and_r23_a_title_counts_only_when_the_file_has_one() {
    let mut owner = owner();
    let mut entry = Entry::new("Renamed by hand");
    entry.url = "shop.example".into();
    entry.login = "mary".into();
    owner.add_entry(entry).unwrap();

    let without = "url,login\nshop.example,mary\n";
    assert_eq!(plan(&owner, without).already(), 1);
    let with = "title,url,login\nShop,shop.example,mary\n";
    assert_eq!(plan(&owner, with).added().len(), 1);
}

#[test]
fn r24_without_an_address_the_title_and_the_login_count() {
    let mut owner = owner();
    import(&mut owner, "title,login\nSafe,mary\n", &[]);
    assert_eq!(plan(&owner, "title,login\nSafe,mary\n").already(), 1);
    assert_eq!(plan(&owner, "title,login\nSafe,bob\n").added().len(), 1);
    assert_eq!(plan(&owner, "title,login\nKey,mary\n").added().len(), 1);
}

#[test]
fn r25_nothing_is_cleaned_up() {
    let mut owner = owner();
    import(&mut owner, "url\nhttps://www.example.com\n", &[]);
    assert_eq!(plan(&owner, "url\nexample.com\n").added().len(), 1);
}

// "Visible to"

#[test]
fn r27_nobody_ticked_means_seen_by_nobody() {
    let mut owner = owner();
    let bob = invite(&mut owner, "Bob", BOB);
    import(&mut owner, "title\nBank\n", &[]);
    assert!(titles(&owner, &bob).is_empty());
}

#[test]
fn r28_and_r29_and_r30_the_people_ticked_see_the_whole_file() {
    let mut owner = owner();
    let bob = invite(&mut owner, "Bob", BOB);
    let anna = invite(&mut owner, "Anna", ANNA);
    let private = owner.add_entry(Entry::new("Private")).unwrap();
    import(&mut owner, "title\nNetflix\n", std::slice::from_ref(&bob));
    import(
        &mut owner,
        "title\nNetflix\nBank\n",
        std::slice::from_ref(&anna),
    );

    assert_eq!(titles(&owner, &bob), ["Netflix"]);
    assert_eq!(titles(&owner, &anna), ["Netflix", "Bank"]);

    owner.set_visible(&private, &bob, true).unwrap();
    let vault = saved(&mut owner);
    for (passphrase, count) in [(BOB, 2), (ANNA, 2)] {
        let Unlocked::Beneficiary(view) = vault.unlock(&Passphrase::new(passphrase)).unwrap()
        else {
            panic!("this is the passphrase of a beneficiary");
        };
        assert_eq!(view.entries().len(), count);
    }
}

#[test]
fn an_unknown_person_changes_nothing() {
    let mut owner = owner();
    let bob = invite(&mut owner, "Bob", BOB);
    owner.remove_beneficiary(&bob).unwrap();
    let plan = plan(&owner, "title\nBank\n");
    assert!(owner.import(plan, &[bob]).unwrap_err().is_not_found());
    assert_eq!(owner.entries().len(), 0);
}

// Limits

/// A file of `count` entries, numbered from `from`.
fn numbered(from: usize, count: usize) -> String {
    let lines = (from..from + count).map(|n| format!("Entry {n}\n"));
    std::iter::once("title\n".to_owned()).chain(lines).collect()
}

#[test]
fn r31_and_r32_the_free_places_are_all_or_nothing() {
    let mut owner = owner();
    import(&mut owner, &numbered(0, 900), &[]);

    let fits = plan(&owner, &numbered(900, 99));
    assert!(!fits.is_over_limit());

    let too_many = plan(&owner, &numbered(900, 100));
    assert!(too_many.is_over_limit());
    assert_eq!((too_many.added().len(), too_many.free()), (100, 99));
    assert!(
        owner
            .import(too_many, &[])
            .unwrap_err()
            .is_too_many_entries()
    );
    assert_eq!(owner.entries().len(), 900);

    owner.import(fits, &[]).unwrap();
    assert_eq!(owner.entries().len(), MAX_ENTRIES);
    let known = plan(&owner, &numbered(0, 3));
    assert_eq!((known.added().len(), known.already()), (0, 3));
    owner.import(known, &[]).unwrap();
}

#[test]
fn r33_each_field_is_refused_one_character_above_its_limit() {
    let fields = [
        ("title", Field::Title, MAX_TITLE_CHARS),
        ("url", Field::Url, MAX_URL_CHARS),
        ("login", Field::Login, MAX_LOGIN_CHARS),
        ("password", Field::Password, MAX_PASSWORD_CHARS),
        ("procedure", Field::Procedure, MAX_PROCEDURE_CHARS),
        ("notes", Field::Notes, MAX_NOTES_CHARS),
    ];
    for (name, field, max) in fields {
        // A title first, except when the title is the field under test.
        let (header, start) = if field == Field::Title {
            (name.to_owned(), "")
        } else {
            (format!("title,{name}"), "Fake,")
        };
        let at = "é".repeat(max);
        let file = format!("{header}\n{start}{at}\n{start}{at}é\n");
        let plan = plan(&owner(), &file);
        assert_eq!(plan.added().len(), 1);
        let reason = Reason::TooLong {
            field,
            length: max + 1,
            max,
        };
        assert_eq!(plan.left_out(), [LeftOut { line: 3, reason }]);
    }
}

#[test]
fn r34_the_ticked_columns_count_in_the_limit_of_the_notes() {
    let file = format!("title,notes,more\nBank,{},x\n", "n".repeat(MAX_NOTES_CHARS));
    let table = table(&file);
    let columns = Columns {
        extra: vec![2],
        ..Columns::guess(&table)
    };
    let plan = owner().plan_import(&table, &columns);
    assert!(matches!(
        plan.left_out()[0].reason,
        Reason::TooLong {
            field: Field::Notes,
            ..
        }
    ));
}

#[test]
fn r35_a_line_without_title_and_address_is_named() {
    let plan = plan(&owner(), "title,url,login\nBank,,\n,,mary\n");
    let reason = Reason::NoTitle;
    assert_eq!(plan.left_out(), [LeftOut { line: 3, reason }]);
}

// Empty lines and number of values

#[test]
fn r36_empty_lines_are_ignored_and_line_numbers_stay_right() {
    let file = "\ntitle,login\n,\nBank,mary\n\n,\n,mary\n,\n";
    let plan = plan(&owner(), file);
    assert_eq!((plan.lines_read(), plan.added().len()), (2, 1));
    assert_eq!(plan.left_out()[0].line, 7);
}

#[test]
fn r37_a_file_without_a_line_is_refused() {
    for file in ["", "\n\n", ",,\n,,\n"] {
        assert!(refusal(file.as_bytes()).is_csv_no_line());
    }
    let names_only = plan(&owner(), "title,login\n,\n");
    assert_eq!(names_only.lines_read(), 0);
}

#[test]
fn r38_too_many_values_leave_the_line_out() {
    let file = "title,login,password,notes\nBank,mary,abc,def,joint\nShop,mary,SAMPLE-1,\n";
    let plan = plan(&owner(), file);
    let reason = Reason::TooManyValues {
        values: 5,
        columns: 4,
    };
    assert_eq!(plan.left_out(), [LeftOut { line: 2, reason }]);
    assert_eq!(plan.added().len(), 1);
}

#[test]
fn r39_and_r40_missing_and_extra_empty_values_are_accepted() {
    let plan = plan(&owner(), "title,login,password\nBank,mary\nShop,a,b,,,\n");
    assert_eq!(plan.added().len(), 2);
    assert!(plan.added()[0].entry().password.is_empty());
}

#[test]
fn debug_hides_the_content() {
    let table = table("title,password\nHidden,SAMPLE-1\n");
    let plan = owner().plan_import(&table, &Columns::guess(&table));
    let shown = format!("{table:?} {plan:?} {:?}", plan.added()[0]);
    for hidden in ["Hidden", "SAMPLE"] {
        assert!(!shown.contains(hidden));
    }
}
