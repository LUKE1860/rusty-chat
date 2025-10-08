<script setup lang="ts">
import Login from './Login.vue';
</script>
<template>
<div class="main">
<form class="box">
<div class="field">
<Login/>
</div>
</form>
</div>
</template>
<!--Styles for the body and main-->
<style lang="scss">
@use 'bulma/sass' with(
$box-color:red,
$box-radius:200px 600px,
$button-border-width:20px,
);
body{
    position: relative;
    width:100%;
    height:100vh;
}
.main{
position:absolute;
top:50%;
left:50%;
transform: translate(-50%, -50%);
}
.box{
max-width:fit-content;
margin-inline:auto;  
}


</style>