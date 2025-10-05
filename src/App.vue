<!--Used for communication between rust and typescript-->

<script setup lang="ts">
import { ref } from "vue";
import  Input from './components/Input.vue';
import  Dialog from './components/Dialog.vue';
import { invoke } from "@tauri-apps/api/core";
import { BField, BInput,BButton} from "buefy";

import { defineComponent } from "vue";

</script>
<template>
<router-view>
    
</router-view>

</template>
<style scoped>

.box{
--bulma-box-color:#251c63,
}
</style>
