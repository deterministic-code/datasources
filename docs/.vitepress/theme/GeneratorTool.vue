<script setup>
import { onMounted, ref } from "vue";
import { withBase } from "vitepress";

const dialect = ref("typescript");
const target = ref("types");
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

onMounted(async () => {
  try {
    const href = withBase("/generator.js");
    const source = await fetch(href).then((response) => {
      if (!response.ok) throw new Error(`failed to load generator.js (${response.status})`);
      return response.text();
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
    );
  } catch (caught) {
    error.value = caught instanceof Error ? caught.message : String(caught);
  }
};
</script>

<template>
  <div class="docs-tool">
    <label class="docs-tool-label" for="generator-dialect">Dialect</label>
    <select id="generator-dialect" v-model="dialect" class="docs-tool-select">
      <option value="csharp">csharp</option>
      <option value="typescript">typescript</option>
      <option value="rust">rust</option>
    </select>
    <label class="docs-tool-label" for="generator-target">Target</label>
    <select id="generator-target" v-model="target" class="docs-tool-select">
      <option value="types">types</option>
      <option value="repositories">repositories</option>
      <option value="services">services</option>
    </select>
    <label class="docs-tool-label" for="generator-types">types.yaml</label>
    <textarea
      id="generator-types"
      v-model="typesYaml"
      class="docs-tool-input"
      rows="14"
      spellcheck="false"
    />
    <label class="docs-tool-label" for="generator-datasource">datasource.yaml</label>
    <textarea
      id="generator-datasource"
      v-model="datasourceYaml"
      class="docs-tool-input"
      rows="6"
      spellcheck="false"
    />
    <label class="docs-tool-label" for="generator-services">services.yaml</label>
    <textarea
      id="generator-services"
      v-model="servicesYaml"
      class="docs-tool-input"
      rows="6"
      spellcheck="false"
    />
    <button type="button" class="docs-tool-run" :disabled="!ready" @click="run">
      Generate
    </button>
    <p v-if="error" class="docs-tool-error">{{ error }}</p>
    <div v-for="file in files" :key="file.filename" class="docs-tool-file">
      <h4>{{ file.filename }}</h4>
      <pre>{{ file.contents }}</pre>
    </div>
  </div>
</template>
