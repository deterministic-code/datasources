import type { DefaultValueOptions } from "./DefaultValueOptions.ts";
import { PostgresRowTypeConverters } from "./converters/PostgresRowTypeConverters.ts";

export const EMPTY_UUID = "00000000-0000-0000-0000-000000000000";

export type SpecToken = {
  spec: RegExp;
  specText?: (arg: string) => string;
};

export type DefaultEntry = SpecToken & {
  native: (arg: string) => string;
  reverse: RegExp;
};

type DefaultToken = { token: string; arg?: string | boolean };

const NUMERIC_TYPES = [
  "integer",
  "unsignedinteger",
  "smallinteger",
  "unsignedsmallinteger",
  "biginteger",
  "unsignedbiginteger",
  "float",
  "decimal",
] as const;
const NUMERIC_LITERAL_TYPES = new Set<string>([...NUMERIC_TYPES, "reference"]);

const CALL_FORM = /^([A-Za-z]+)\('(.*)'\)$/;
const quotedReverse = /^'(.*)'$/;
const identity = (arg: string): string => arg;
const intLit: SpecToken = { spec: /^-?[0-9]+$/, specText: identity };
const uintLit: SpecToken = { spec: /^[0-9]+$/, specText: identity };
const floatLit: SpecToken = { spec: /^-?[0-9]+(\.[0-9]+)?$/, specText: identity };

export const sqlStringLiteral = (value: string | number | boolean | null | undefined): string =>
  `'${String(value).replace(/'/g, "''")}'`;

const escapeRe = (text: string): string => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
const exact = (text: string): RegExp => new RegExp(`^${escapeRe(text)}$`);
const quoted = (arg: string): string => sqlStringLiteral(arg);
const callTokenName = (name: string): string => (name === "uuid" ? "Uuid" : name);

const token = (specToken: SpecToken, native: (arg: string) => string, reverse: RegExp): DefaultEntry => ({
  ...specToken,
  native,
  reverse,
});

export class DefaultValueConverter {
  static readonly spec: Record<string, Record<string, SpecToken>> = {
    string: { String: { spec: /^.*$/, specText: identity } },
    character: { String: { spec: /^.+$/, specText: identity } },
    integer: { Numeric: intLit },
    unsignedinteger: { Numeric: uintLit },
    smallinteger: { Numeric: intLit },
    unsignedsmallinteger: { Numeric: uintLit },
    biginteger: { Numeric: intLit },
    unsignedbiginteger: { Numeric: uintLit },
    float: { Numeric: floatLit },
    decimal: { Numeric: floatLit, String: { spec: /^.*$/, specText: identity } },
    boolean: { Boolean: { spec: /^(true|false|0|1)$/, specText: identity } },
    datetime: {
      Now: { spec: /^Now$/ },
      UtcNow: { spec: /^UtcNow$/ },
      DateTime: {
        spec: /^DateTime\('[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}(Z|[+-][0-9]{2}:[0-9]{2})'\)$/,
        specText: (arg) => `DateTime('${arg}')`,
      },
    },
    binary: {
      Hex: { spec: /^Hex\('([0-9a-fA-F]{2})*'\)$/, specText: (arg) => `Hex('${arg}')` },
    },
    uuid: {
      NewId: { spec: /^NewId$/ },
      Empty: { spec: /^Empty$/ },
      Uuid: {
        spec: /^uuid\('[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}'\)$/,
        specText: (arg) => `uuid('${arg}')`,
      },
    },
    reference: {},
  };

  readonly dictionary: Record<string, Record<string, DefaultEntry>>;

  constructor(options: DefaultValueOptions) {
    this.dictionary = DefaultValueConverter.dictionaryOf(options);
  }

  static parse(specType: string, value: unknown): DefaultToken {
    if (value === undefined || value === null) return { token: "None" };
    const v = String(value);
    const call = CALL_FORM.exec(v);
    if (call !== null) return { token: callTokenName(call[1]!), arg: call[2] };
    if (specType === "boolean") {
      if (typeof value === "boolean") return { token: "Boolean", arg: value };
      const converted = /^-?\d+$/.test(v)
        ? PostgresRowTypeConverters.number?.boolean?.convert(Number(v))
        : undefined;
      if (typeof converted === "boolean") return { token: "Boolean", arg: converted ? "true" : "false" };
      return { token: "Boolean", arg: v === "true" ? "true" : "false" };
    }
    if (NUMERIC_LITERAL_TYPES.has(specType)) return { token: "Numeric", arg: v };
    if (specType === "datetime") {
      if (v === "Now") return { token: "Now" };
      if (v === "UtcNow") return { token: "UtcNow" };
      return { token: "DateTime", arg: v };
    }
    if (specType === "uuid") {
      if (v === "NewId") return { token: "NewId" };
      if (v === "Empty") return { token: "Empty" };
      return { token: "Uuid", arg: v };
    }
    if (specType === "binary") return { token: "Hex", arg: v };
    return { token: "String", arg: v };
  }

  convert = (specType: string, text: string): string | null => {
    const parsed = DefaultValueConverter.parse(specType, text);
    if (parsed.token === "None") return null;
    const entries = this.dictionary[specType];
    if (entries === undefined) throw new Error(`Unknown spec field type: ${specType}`);
    const entry = entries[parsed.token];
    if (entry === undefined) return null;
    if (!entry.spec.test(text)) {
      throw new Error(`default_value '${text}' is not a valid ${specType} ${parsed.token} default`);
    }
    const expr = entry.native(parsed.arg === undefined ? "" : String(parsed.arg));
    return expr === "" ? null : expr;
  };

  reverseConvert = (specType: string, native: string): string => {
    const entries = this.dictionary[specType];
    if (entries === undefined) throw new Error(`Unknown spec field type: ${specType}`);
    for (const [name, entry] of Object.entries(entries)) {
      const match = entry.reverse.exec(native);
      if (match === null) continue;
      const arg = match.slice(1).find((group) => group !== undefined) ?? "";
      return entry.specText === undefined ? name : entry.specText(arg);
    }
    throw new Error(`Native default '${native}' is not a valid ${specType} default`);
  };

  private static dictionaryOf = (
    opts: DefaultValueOptions,
  ): Record<string, Record<string, DefaultEntry>> => {
    const spec = DefaultValueConverter.spec;
    const newId = opts.newId();
    const now = opts.now();
    const utcNow = opts.utcNow();
    const numericEntries = (type: (typeof NUMERIC_TYPES)[number]): Record<string, DefaultEntry> => {
      const numeric = spec[type]!.Numeric!;
      return {
        Numeric: token(numeric, identity, numeric.spec),
        String: token(numeric, identity, numeric.spec),
      };
    };
    const quote = opts.quote ?? quoted;
    const quoteReverse = opts.quoteReverse ?? quotedReverse;
    const quotedString = {
      String: token(spec.string.String!, quote, quoteReverse),
      Numeric: token(spec.string.String!, quote, quoteReverse),
    };
    const dictionary: Record<string, Record<string, DefaultEntry>> = {
      string: quotedString,
      character: {
        String: token(spec.character.String!, quote, quoteReverse),
        Numeric: token(spec.character.String!, quote, quoteReverse),
      },
      boolean: {
        Boolean: token(
          spec.boolean.Boolean!,
          (arg) => (arg === "true" ? opts.booleanOn : opts.booleanOff),
          new RegExp(`^(${escapeRe(opts.booleanOn)}|${escapeRe(opts.booleanOff)})$`),
        ),
      },
      datetime: {
        Now: token(spec.datetime.Now!, () => now, exact(now)),
        UtcNow: token(spec.datetime.UtcNow!, () => utcNow, exact(utcNow)),
        DateTime: token(spec.datetime.DateTime!, quoted, quotedReverse),
      },
      binary: {
        Hex: token(spec.binary.Hex!, opts.hex, opts.hexReverse),
      },
      uuid: {
        NewId: token(spec.uuid.NewId!, () => newId, exact(newId)),
        Empty: token(spec.uuid.Empty!, () => quoted(EMPTY_UUID), exact(quoted(EMPTY_UUID))),
        Uuid: token(spec.uuid.Uuid!, quoted, quotedReverse),
      },
      reference: {},
    };
    for (const type of NUMERIC_TYPES) dictionary[type] = numericEntries(type);
    return dictionary;
  };
}
