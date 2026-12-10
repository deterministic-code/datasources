<script setup>
import { onMounted, ref } from "vue";

const sql = ref("SELECT id FROM users WHERE name = $name");
const kind = ref("");
const rendered = ref("");
const matches = ref(null);
const error = ref("");
const ready = ref(false);
let validate = null;

onMounted(async () => {
  const mod = await import("../../../typescript/datasources/src/statements/validateStatement.ts");
  validate = mod.validateStatement;
  ready.value = true;
});

const run = () => {
  error.value = "";
  kind.value = "";
  rendered.value = "";
  matches.value = null;
  try {
    const check = validate(sql.value);
    kind.value = check.kind;
    rendered.value = check.rendered;
    matches.value = check.matches;
  } catch (caught) {
    error.value = caught instanceof Error ? caught.message : String(caught);
  }
};
</script>

<template>
  <div class="docs-tool">
    <label class="docs-tool-label" for="statement-sql">SQL</label>
    <textarea
      id="statement-sql"
      v-model="sql"
      class="docs-tool-input"
      rows="8"
      spellcheck="false"
    />
    <button type="button" class="docs-tool-run" :disabled="!ready" @click="run">
      Validate
    </button>
    <p v-if="error" class="docs-tool-error">{{ error }}</p>
    <dl v-else-if="kind" class="docs-tool-result">
      <dt>Kind</dt>
      <dd>{{ kind }}</dd>
      <dt>Rendered</dt>
      <dd>
        <pre>{{ rendered }}</pre>
      </dd>
      <dt>Round-trip</dt>
      <dd>{{ matches ? "matches input" : "does not match input" }}</dd>
    </dl>
  </div>
</template>
