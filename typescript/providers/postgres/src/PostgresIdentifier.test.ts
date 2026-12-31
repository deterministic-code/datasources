import {
  CheckConstraint,
  ForeignKey,
  PrimaryKey,
  UniqueConstraint,
  type ITableConstraint,
} from "@deterministic-code/datasources";
import { describe, expect, it } from "vitest";
import { fitPostgresConstraint, fitPostgresIdentifier } from "./PostgresIdentifier.ts";

const bytesOf = (name: string): number => new TextEncoder().encode(name).length;

describe("fitPostgresIdentifier", () => {
  it("leaves a name that already fits", () => {
    const name = "a".repeat(63);
    expect(fitPostgresIdentifier(name)).toBe(name);
    expect(fitPostgresIdentifier("users_email_index")).toBe("users_email_index");
  });

  it("truncates a long name and keeps a hash of the full name", () => {
    expect(fitPostgresIdentifier("a".repeat(64))).toBe(`${"a".repeat(56)}_d96f0f`);
    expect(fitPostgresIdentifier("game_journey_settings_game_journey_setting_category_type_id_index")).toBe(
      "game_journey_settings_game_journey_setting_categor_d88931_index",
    );
    expect(fitPostgresIdentifier("trg_game_journey_setting_category_preference_option_values_updated_at")).toBe(
      "trg_game_journey_setting_category_preference_8e15ab_updated_at",
    );
    expect(fitPostgresIdentifier("notification-types-channel-name-and-something-very-long-foreign-key")).toBe(
      "notification-types-channel-name-and-somethin-61b8c2-foreign-key",
    );
    expect(fitPostgresIdentifier(`${"a".repeat(56)}_${"b".repeat(9)}`)).toBe(`${"a".repeat(56)}_a955d9`);
    expect(fitPostgresIdentifier("GameJourneySettingsGameJourneySettingCategoryTypeIdentifierForeignKey")).toBe(
      "GameJourneySettingsGameJourneySettingCategoryT_aa3be2ForeignKey",
    );
    expect(fitPostgresIdentifier("GAME_JOURNEY_SETTINGS_GAME_JOURNEY_SETTING_CATEGORY_TYPE_ID_INDEX")).toBe(
      "GAME_JOURNEY_SETTINGS_GAME_JOURNEY_SETTING_CATEGOR_3bfc58_INDEX",
    );
  });

  it("keeps names that collide after a 63-byte truncation unique", () => {
    const left = "identity_provider_linked_users_identity_provider_linked_users_base_identity_provider_id_index";
    const right = "identity_provider_linked_users_identity_provider_linked_users_base_user_id_index";
    expect(left.slice(0, 63)).toBe(right.slice(0, 63));
    const fittedLeft = fitPostgresIdentifier(left);
    const fittedRight = fitPostgresIdentifier(right);
    expect(fittedLeft).toBe("identity_provider_linked_users_identity_provider_l_1d9fbc_index");
    expect(fittedRight).toBe("identity_provider_linked_users_identity_provider_l_c1ee7b_index");
    expect(fittedLeft).not.toBe(fittedRight);
    expect(bytesOf(fittedLeft)).toBeLessThanOrEqual(63);
    expect(bytesOf(fittedRight)).toBeLessThanOrEqual(63);
  });

  it("fits each constraint kind and rejects an unknown kind", () => {
    const long = "n".repeat(70);
    const primary = fitPostgresConstraint(new PrimaryKey(long, ["id"])) as PrimaryKey;
    const foreign = fitPostgresConstraint(
      new ForeignKey(long, ["user_id"], "users", ["id"], "cascade", "restrict"),
    ) as ForeignKey;
    const unique = fitPostgresConstraint(new UniqueConstraint(long, ["email"])) as UniqueConstraint;
    const check = fitPostgresConstraint(new CheckConstraint(long, "1 = 1")) as CheckConstraint;
    expect(primary.name).toBe(fitPostgresIdentifier(long));
    expect(primary.columns).toEqual(["id"]);
    expect(foreign.name).toBe(fitPostgresIdentifier(long));
    expect(foreign.onDelete).toBe("cascade");
    expect(foreign.onUpdate).toBe("restrict");
    expect(foreign.referencesTable).toBe("users");
    expect(unique.name).toBe(fitPostgresIdentifier(long));
    expect(unique.columns).toEqual(["email"]);
    expect(check.name).toBe(fitPostgresIdentifier(long));
    expect(check.expression).toBe("1 = 1");
    expect(() => fitPostgresConstraint({ kind: "missing", name: long } as unknown as ITableConstraint)).toThrow(
      /empty constraint/,
    );
  });
});
