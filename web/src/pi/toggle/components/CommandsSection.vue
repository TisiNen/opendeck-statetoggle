<script setup>
import CommandField from './CommandField.vue'
</script>

<template>
  <section>
    <h2>Commands</h2>
    <CommandField label="On command" field="on_command" placeholder="command to turn it on" />
    <CommandField label="Off command" field="off_command" placeholder="command to turn it off" />
    <CommandField
      label="State command"
      field="state_command"
      placeholder="on when exit 0,off when non-zero"
    />
    <p class="hint">
      State command exit code <code>0</code> = on, anything else = off. Pressing the key runs <em>Off command</em> when on,
      <em>On command</em> when off. Leave the state command empty for a plain toggle without polling.
    </p>
  </section>
</template>
