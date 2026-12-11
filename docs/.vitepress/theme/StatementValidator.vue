<script setup>
import { onMounted, ref } from "vue";

const sql = ref("SELECT id FROM users WHERE name = $name");
const statement = ref("");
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
  statement.value = "";
  rendered.value = "";
  matches.value = null;
  try {
    const check = validate(sql.value);
    statement.value = JSON.stringify(check.statement, null, 2);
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
    <dl v-else-if="statement" class="docs-tool-result">
      <dt>Statement</dt>
      <dd>
        <pre>{{ statement }}</pre>
      </dd>
      <dt>Rendered</dt>
      <dd>
        <pre>{{ rendered }}</pre>
      </dd>
      <dt>Round-trip</dt>
      <dd>{{ matches ? "matches input" : "does not match input" }}</dd>
    </dl>
  </div>
</template>
