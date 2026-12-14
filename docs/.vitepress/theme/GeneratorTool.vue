<script setup>
import { computed, onMounted, ref } from "vue";
import { withBase } from "vitepress";

const dialect = ref("typescript");
const sqlDialect = ref("sqlite");
const storedProcedures = ref(false);
const sqlDialects = ["sqlite", "postgres", "mysql", "sqlserver", "oracle"];
const target = ref("types");
const yamlTab = ref("types");
const yamlTabs = [
  { id: "types", label: "types.yaml" },
  { id: "datasource", label: "datasource.yaml" },
  { id: "services", label: "services.yaml" },
];
const typesYaml = ref(`version: 1.0.0
types:
  - contact:
      tags: [datasource_type]
      fields:
        - id:
            type: integer
            is_id: true
        - email:
            type: string
        - first_name:
            type: string
        - last_name:
            type: string
        - is_enabled:
            type: boolean
            default_value: true
        - version:
            type: integer
        - created:
            type: datetime
        - updated:
            type: datetime
  - contact_create:
      tags: [view_type, create_input]
      inherits: contact
      remove_fields:
        - id
        - version
`);
const datasourceYaml = ref(`version: 1.0.0
includes:
  - types:
      filter: tag == "datasource_type" || tag == "view_type"
types:
  - contact:
      mapping: contacts
      fields:
        - email:
            mapping: email_address
        - version:
            include_in_create: false
            include_in_update: false
            is_optimistic_concurrency: true
`);
const servicesYaml = ref(`version: 1.0.0
services:
  - contacts:
      tags: [crud_service]
      types: [contact]
      methods:
        - create:
            input: contact_create
            output: contact
            options:
              - name: create_model
                value: contact_create
        - get_by_email:
            input: string
            output: contact[]
        - get_by_first_name_and_last_name:
            input: string
            output: contact[]
        - update_by:
            input: contact
            output: contact
            options:
              - name: optimistic_concurrency
                value: version
        - delete_by:
            input: contact
            output: contact
            options:
              - name: optimistic_concurrency
                value: version
        - delete_by_email:
            input: string
            output: contact
`);
const files = ref([]);
const error = ref("");
const ready = ref(false);
let generateFromFiles = null;

const yamlByTab = {
  types: typesYaml,
  datasource: datasourceYaml,
  services: servicesYaml,
};

const activeYaml = computed({
  get() {
    const source = yamlByTab[yamlTab.value];
    if (!source) throw new Error(`unknown yaml tab ${yamlTab.value}`);
    return source.value;
  },
  set(value) {
    const source = yamlByTab[yamlTab.value];
    if (!source) throw new Error(`unknown yaml tab ${yamlTab.value}`);
    source.value = value;
  },
});

const generated = computed(() =>
  files.value.map((file) => `// ${file.filename}\n${file.contents.replace(/\s+$/, "")}\n`).join("\n"),
);

onMounted(async () => {
  try {
    const href = withBase("/generator.js");
    const source = await fetch(href, { cache: "no-store" }).then(async (response) => {
      if (!response.ok) throw new Error(`failed to load generator.js (${response.status})`);
      const text = await response.text();
      if (text.trimStart().startsWith("<")) {
        throw new Error("generator.js was HTML");
      }
      return text;
    });
    const url = URL.createObjectURL(new Blob([source], { type: "text/javascript" }));
    try {
      const mod = await import(url);
      generateFromFiles = mod.generateFromFiles;
      ready.value = true;
    } finally {
      URL.revokeObjectURL(url);
    }
  } catch (caught) {
    error.value = caught instanceof Error ? caught.message : String(caught);
  }
});

const run = async () => {
  error.value = "";
  files.value = [];
  try {
    files.value = await generateFromFiles(
      {
        "types.yaml": typesYaml.value,
        "datasource.yaml": datasourceYaml.value,
        "services.yaml": servicesYaml.value,
      },
      dialect.value,
      target.value,
      sqlDialect.value,
      storedProcedures.value,
    );
  } catch (caught) {
    error.value = caught instanceof Error ? caught.message : String(caught);
  }
};
</script>

<template>
  <div class="docs-tool generator-tool">
    <div class="generator-options">
      <div v-if="target === 'sql'" class="generator-field">
        <label class="docs-tool-label" for="generator-sql-dialect">Dialect</label>
        <select id="generator-sql-dialect" v-model="sqlDialect" class="docs-tool-select">
          <option v-for="name in sqlDialects" :key="name" :value="name">{{ name }}</option>
        </select>
      </div>
      <div v-else class="generator-field">
        <label class="docs-tool-label" for="generator-dialect">Dialect</label>
        <select id="generator-dialect" v-model="dialect" class="docs-tool-select">
          <option value="csharp">csharp</option>
          <option value="typescript">typescript</option>
          <option value="rust">rust</option>
        </select>
      </div>
      <label class="generator-check" for="generator-stored-procedures">
        <input id="generator-stored-procedures" v-model="storedProcedures" type="checkbox" />
        Stored procedures
      </label>
      <div class="generator-field">
        <label class="docs-tool-label" for="generator-target">Target</label>
        <select id="generator-target" v-model="target" class="docs-tool-select">
          <option value="types">types</option>
          <option value="schema">schema</option>
          <option value="repositories">repositories</option>
          <option value="services">services</option>
          <option value="sql">sql</option>
        </select>
      </div>
    </div>
    <div class="generator-columns">
      <div class="generator-pane">
        <div class="generator-tabs" role="tablist" aria-label="Input files">
          <button
            v-for="tab in yamlTabs"
            :id="`generator-tab-${tab.id}`"
            :key="tab.id"
            type="button"
            role="tab"
            :aria-selected="yamlTab === tab.id"
            aria-controls="generator-yaml-panel"
            @click="yamlTab = tab.id"
          >
            {{ tab.label }}
          </button>
        </div>
        <div
          id="generator-yaml-panel"
          class="generator-panel"
          role="tabpanel"
          :aria-labelledby="`generator-tab-${yamlTab}`"
        >
          <textarea
            id="generator-yaml"
            v-model="activeYaml"
            class="docs-tool-input generator-editor"
            spellcheck="false"
          />
        </div>
      </div>
      <div class="generator-pane">
        <div class="generator-output-label">Generated</div>
        <div class="generator-panel">
          <textarea
            id="generator-output"
            class="docs-tool-input generator-editor"
            readonly
            spellcheck="false"
            placeholder="Generated code"
            aria-label="Generated code"
            :value="generated"
          />
        </div>
      </div>
    </div>
    <div class="generator-actions">
      <button type="button" class="docs-tool-run" :disabled="!ready" @click="run">
        Generate
      </button>
    </div>
    <p v-if="error" class="docs-tool-error">{{ error }}</p>
  </div>
</template>
