#!/bin/bash

xport FLAG_1="${FLAG:0:21}"
export FLAG_2="${FLAG:21:16}"
export FLAG_3="${FLAG:37}"
unset FLAG

xec java -jar /app/kevincorp.jar
