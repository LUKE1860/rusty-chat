<script setup lang="ts">
import { ref } from "vue";
import { BField, BInput} from "buefy";
import { defineComponent } from "vue";

</script>

<template>
   <section>
   <b-field 
     label="E-mail"
     type="is-danger"
     message="This email is invalid"
     horizontal
   >
   <b-input
   type="mail"
   v-model="name"
   placeholder="E-mail"
   >
   </b-input>
   </b-field>
   <b-field 
     label="Password"
     horizontal
   >
   <b-input
   type="password"
   v-model="password"
   placeholder="Password"
   password-reveal
   >
   </b-input>
   </b-field>

   </section>
</template>
   <script lang="ts">
import { defineComponent } from "vue";
import { BButton } from "buefy";

export default defineComponent({
    components: {
        BField,
        BInput,
    },
    data() {
        return {
            name: null,
            password:null,
        };
    },
    watch:{
        name,password:function(){
            this.$emit('info',this.name,this.password);
        }
    },
  });
</script>
<style scoped>
section{
  position: relative;
}
</style>