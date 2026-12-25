# Whitespace Prediction Diagnostics

Total predictions: 4475730
Total errors: 8709
Accuracy: 99.81%

## Error Patterns (sorted by frequency)

### """ + """ (381 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "A Tom le gusta María." "Sí, lo sé."
  - "A decir verdad, tengo vértigo." "¡Eres un cobarde!"
  - "A ella le gusta la música." "A mí también."

### "ver" + "te" (375 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - "Honestamente," "no se si esta bien verte de nuevo."
  - A Tom no le apetecerá verte.
  - A Tom no le gustará verte.

### "—" + "¿" (319 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —¿A dónde vamos? —le dije en el taxi.
  - —¿A dónde? —le digo.
  - —¿A la cama?

### "—" + "dice" (286 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Bueno —dice el señor Ruiz—.
  - Entonces no es el libro que quiero —dice el espía.
  - Es él —dice el policía.

### "—" + "me" (241 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Es ilegal usar estándares de Rubricum en Starlanding —me interrumpió David.
  - Es tu dinero —me dice Rubén—.
  - Gracias por todo —me dijo Rubén, y se fue con el dinero.

### "," + """ (218 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Castillo", "volante" y "tren" son polisémicos.
  - "Cautivos del Rayo Cósmico", "La Gran Helada" y otros.
  - "Criterio" viene del latín, "criterium."

### "—" + "¡" (210 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —¡A casa, Coco!
  - —¡A la derecha! —dice Simón—.
  - —¡A la derecha! —me dice—.

### "?" + "—" (161 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Pero el libro es de usted, ¿verdad? —dice el espía—.
  - ¿Afuera? —dice Diego.
  - ¿Al trabajo? —dice Firulais—.

### "de" + """ (133 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Dr." es una abreviatura de "doctor".
  - "Kioto" es un anagrama de "Tokio".
  - "Rojos" cuidando hijos de "rojos".

### "—" + "le" (119 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Nada tiene que agradecerme, padre Godoy—le dijo el arzobispo.
  - —Ahora no, papá —le dije—.
  - —Aquí el faro —le digo—.

### "!" + "—" (111 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Entonces tengo un hijo! —me dijo, muy feliz.
  - ¡Eso no es nada! —dice ella—.
  - ¡Hijo mío! —me dijo.

### "»" + "«" (106 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - «Alguien se tiró un pedo.» «¡No fui yo!»
  - «Amanda está embarazada.» «¿Va a ser niño o niña?»
  - «Es un problema.» «No es ningún problema.»

### "—" + "dijo" (98 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - A Zenna —dijo Rudolph—.
  - Así no se me entumecen los dedos —dijo.
  - Aunque tampoco me sorprendería demasiado que hubiera alguno —dijo.

### "es" + """ (96 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Ahora saben lo que es "tener un papá zombie.
  - A pesar de que para ella es "música de negros".
  - Así que esto es "Bacarau".

### "dice" + "—" (93 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —A mí también me gusta el pueblo —me dice—.
  - —A veces —dice—.
  - —Ahora tengo miedo —me dice—.

### "el" + """ (93 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - A aquel tipo le obsesionaba el "snuff".
  - Ahora los pibes se matan de risa con el "compromiso" ¿Quién se compromete ahora?
  - Algo sobre el "Academic".

### "—" + "No" (75 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —No creo en los fantasmas —dice—.
  - —No entiendo —le dije—.
  - —No es lo que yo quería —me dice—, pero también es bueno.

### """ + "es" (74 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "A" es la primera letra del alfabeto.
  - "Ah" es una interjección.
  - "America" es genial.

### "con" + """ (73 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Escopeta" rima con "morisqueta".
  - "Pyar hota hai" y Paro, se escriben con "p".
  - Abrimos con "Sweet Caroline", ¿de acuerdo?

### """ + "en" (72 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Basajaun" quiere decir "el señor del bosque" en euskera.
  - "Beautiful" en un tipo de letra clásico y potente.
  - "Göttlich verflucht" en alemán.

### "un" + """ (72 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - A mi parecer tu ropa es propia de un "centro vacacional".
  - Ahora él tiene un "Moskóvich", y enloqueció la comadre.
  - Aquel chico la utilizó para hacer un "snuff".

### "¿" + "Qué" (66 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Qué andas haciendo?
  - ¿ Qué beneficio le sacas?
  - ¿ Qué beneficio le saco?

### "," + "¿" (58 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - A ver dime,¿cómo carajos voy a moler?
  - A ver,¿por qué no jugaste el juego éste?
  - Ah,¿no te dan permiso?

### "dice" + """ (58 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Acá hay un papelito que dice "Temo" ¿Qué temés?
  - Acá se dice "qué curada".
  - Ahora soy yo la que dice "no".

### "decir" + """ (57 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Argi Beltz" quiere decir "luz negra".
  - "Basajaun" quiere decir "el señor del bosque" en euskera.
  - "Menéame" resulta querer decir "menéame".

### """ + "y" (55 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Castillo", "volante" y "tren" son polisémicos.
  - "Cautivos del Rayo Cósmico", "La Gran Helada" y otros.
  - "Centro" y "Friedrich's Grove".

### "llama" + """ (51 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - A esto se le llama "tener un síncope", ¿no es así?
  - A las esposas de los desaparecidos aquí se les llama "semiviudas".
  - A los niños cuyos padres están muertos se les llama "huérfanos".

### "significa" + """ (49 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "El príncipe de las tinieblas" significa "Satanás".
  - "Keiko" significa "la suertuda", no "la suerte".
  - "Miau" significa "guau" en gato.

### "--" + "¿" (48 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - A Dante lo conozco, pero a Alighieri-- ¿Tiene "h"?
  - Además-- ¿Qué otra cosa puedes hacer?
  - Cinco-- ¿listo?

### "haber" + "te" (48 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Bien, encantado de haberte conocido.
  - Debe haberte costado mucho.
  - Debería de haberte dejado una nota.

### "la" + """ (48 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Horror en Abbittyville", la "Abbster".
  - Ah, qué piola, con la "a" escribe cualquiera.
  - Aquí está la "medicina especial".

### "—" + "Porque" (44 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Porque Vargas vive ahí.
  - —Porque ahí vive mi jefe, Vargas —me dijo—.
  - —Porque aquí hay un señor.

### "—" + "Sí" (44 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Sí hay.
  - —Sí —dice Firulais—.
  - —Sí —dice mi abuela—.

### "digo" + "—" (42 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Aquí el faro —le digo—.
  - —El barco está a la izquierda —le digo—.
  - —El dinero del hotel lo tenía Germán —le digo—.

### "en" + """ (41 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Acompáñennos en "Mientras usted duerme".
  - Aparentemente, no está muy contento aquí, en "Shangri-La".
  - Búscala en "McDonald's".

### "—" + "Es" (39 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Es Elena —me dice mi hermano—.
  - —Es Emil.
  - —Es Iván —dijo Gaspar—.

### """ + "de" (38 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "F" de Fracaso.
  - "Ministro" de mierda.
  - "Sharp Dressed Man" de ZZ Top.

### "--" + "¡" (38 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Aunque quizá no sea el trabajo que ella quería para él-- ¡Bien hecho, papá!
  - Cualquier chico que mire tu figura y se enamore-- ¡Debe ser ciego!
  - Cuando oigan-- ¡Eso es!

### "que" + """ (37 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Zum Wohle" es mejor que "Prost".
  - Como todos sabemos, "Bufón" es alguien que "blufea".
  - Creo que "Fever Dog" es un gran paso adelante.

### "dijo" + "—" (36 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Encontramos el error —dijo—.
  - Es más fácil guardar un secreto si sabes exactamente cuál es —dijo—.
  - Navegué en un barco de tres mástiles por el mar de Partman —dijo—.

### "—" + "Lo" (36 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Lo entiendo —dice Lalo—.
  - —Lo entiendo —dice él—.
  - —Lo entiendo, pero eso no está bien.

### "—" + "Yo" (36 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Yo creo que es para tu hijo.
  - —Yo creo que la sopa es para el gato.
  - —Yo estoy bien aquí.

### """ + "¿" (34 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Ab main kya karoon" ¿Qué debo hacer?
  - "Baaton mein hai pada bekar ki" ¿Qué le estará pasando?
  - "Bowwow" ¿sabe?

### "—" + "Entonces" (34 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Entonces Ramiro es muy bueno —dice la señora Prado, y se va.
  - —Entonces Vega ya no me debe nada.
  - —Entonces es para Isabel.

### """ + "o" (33 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "El trío de la lucha contra el crimen violento" o "Sonrisas de los imparables."
  - "Midwest Living" o "Country".
  - Contesta con "sí" o con "no".

### "a" + """ (31 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - A Snowflake le dieron el número de Finkle y le enseñaron a "patear".
  - Dijo que volvería después de ver a "mi Paro".
  - El tipo se parece a "The Thing".

### "—" + "Gracias" (31 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Gracias a ti puedo estar con mi hijo un día a la semana.
  - —Gracias a usted —dice Joaquín.
  - —Gracias a usted, señora.

### """ + "a" (30 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Decirle "sí" al futuro significaba decirle "adiós" a mi papá, para siempre.
  - Dije "buenas noches" a mis padres y me fui a dormir.
  - Diles "adiós" a tus amigos.

### "hacer" + "te" (30 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Así que voy a hacerte una oferta.
  - Comprar una televisión nueva no va a hacerte feliz.
  - Estaba a punto de hacerte la misma pregunta.

### "dijo" + """ (29 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cuando ella dijo "te extrañé" empezó a llorar.
  - Cuando fracasé, él dijo "bien te lo mereces".
  - El blanco no dijo "Negro, negra, vengan y ayúdenme a construir América."

### "palabra" + """ (29 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - A menudo a la palabra "teoría" se le da un mal uso.
  - Aun así, la palabra "Pene" está ahí.
  - Comía barro y palos, y sólo conocía la palabra "biblia".

### "y" + """ (29 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Castillo", "volante" y "tren" son polisémicos.
  - "Centro" y "Friedrich's Grove".
  - "Chile, la felicidad está llegando" y "hola" después.

### "—" + "Está" (29 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Está ahí, Fernando.
  - —Está bien —dice Alicia—.
  - —Está bien —dice Lalo—.

### "los" + """ (28 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Además, estoy en todas las reuniones, en los "emails", vengo todas las semanas.
  - Compañía Sampantong Rickshaw Escondite de los "Cuerpos Heroicos".
  - Creo que he encontrado el plan de financiamiento de los "Cuerpos Heroicos".

### "una" + """ (27 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Así, aun cuando yo tuviera una "Pola", no sacaría tu foto.
  - El suplente que tienes es una "manteca".
  - En el ejército le pusieron una "X" en su mano izquierda.

### "El" + """ (26 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El "Barbas" no lo aprobará, ¿verdad?
  - El "Cien Pies".
  - El "Deux Moulins", ya lo sé.

### "dije" + "—" (26 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - A mí nunca se me habría ocurrido —dije—.
  - Ah —dije—.
  - Averiguaré quiénes, en el malecón, quieren pedir dinero prestado —dije—.

### "haber" + "me" (26 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Deberías haberme dicho antes.
  - El gozo de ver tus expresiones y la bronca de haberme ido tan pronto.
  - Ella me pidió perdón por haberme pisado el pie.

### "—" + "El" (26 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —El año pasado, antes de usted, estuve sola un mes —dice Dora—.
  - —El barco está a la izquierda —le digo—.
  - —El bebé nació hoy —me dice—, y yo no estaba allí.

### "—" + "Pero" (26 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Pero Coco es un perro.
  - —Pero aquí hay una llave, y no es mi llave.
  - —Pero eres una computadora.

### """ + ""¿" (25 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Acabo de hablar con Tom." "¿Sobre qué?" "Sobre lo que hizo Mary."
  - "Aquel día fue la primera vez que sentí miedo" "¿Cómo viviría si me olvidabas?"
  - "Así no es cómo el mundo funciona." "¿Y por qué no puede ser así?"

### "o" + """ (25 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "El trío de la lucha contra el crimen violento" o "Sonrisas de los imparables."
  - "Midwest Living" o "Country".
  - Decir "siempre" o "nunca" desinfla las afirmaciones.

### """ + "no" (24 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Acercarse" no.
  - "Atrás" no es mi jurisdicción.
  - "Bien" no existe en tu vocabulario.

### "como" + """ (24 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El viejo cartero alemán no quiso tocar el paquete marcado como "regalo".
  - Empezó a llorar y a quejarse, diciendo cosas como "¡No es justo!"
  - En Inglaterra al metro no se lo conoce como "subway", sino como "underground".

### "llaman" + """ (23 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - A él lo llaman "toruk makto".
  - Algunas personas también le llaman "la hora dorada".
  - Bueno, los llaman "Los Chaquetas de Cuero", me imaginé un rudo cazador.

### "dicho" + """ (21 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Antes has dicho "buma".
  - Creo que ha dicho "júdete".
  - Ha dicho "Shino".

### "—" + "dije" (21 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - A mí nunca se me habría ocurrido —dije—.
  - Ah —dije—.
  - Al final tengo doce estándares, dos más de los que tenía al principio —dije.

### """ + "significa" (20 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "A dolor" significa que lo primero que perderás serán tus pies.
  - "Arnaud Ripper" significa algo para usted.
  - "El príncipe de las tinieblas" significa "Satanás".

### "¿" + "Y" (20 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Y Chachita?
  - ¿ Y a ti?
  - ¿ Y a usted qué le importa?

### "del" + """ (18 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Aquella noche Cheng interpretó escenas del "Pabellón de las Peonías".
  - Deje ya lo del "Pájaro se ha comido".
  - El nombre original del "Pico de pájaro" era "Pico de aceite".

### "—" + "Hola" (18 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Hola —dice Alicia.
  - —Hola —le digo—.
  - —Hola —me dice él—.

### "tu" + """ (17 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - A la mierda con tu "hola".
  - Cállate y come tu "paratha".
  - Es hora de enseñarle a tu "madre" lo que eres realmente, Howl.

### """ + "que" (15 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Así que, ¡yo merezco mucho de "aquellos" por muchos "estos" que he dado!
  - El mejor "calavera" que la gente tiene.
  - Es una "medecina" que le está haciendo harto bien a mi jefecita.

### "Es" + """ (15 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Es "El Saguaro".
  - Es "El almuerzo de los remeros" de Renoir.
  - Es "El camino de la esperanza".

### "—" + "Por" (15 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Por el examen.
  - —Por favor —me dice—, no digas mi nombre.
  - —Por favor —me dice—, no llame a nadie.

### "dijo" + ":" (14 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - A las diez de la noche, por fin me dijo:
  - Antes de irse en el tren con la bolsa, Tomás me dijo:
  - Antes de salir, Tomás me dijo:

### "era" + """ (14 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Así que ella era "La India", y mi padre era "El Guapo".
  - Así que ella era "La India", y mi padre era "El Guapo".
  - Aunque creí que en esta ciudad, el sistema era "uno tú, uno yo".

### "para" + """ (14 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Sho", como el carácter para "oveja".
  - Bueno, utilicé parte del caso para "Los intrusos de la cloaca".
  - Dos veces para "no".

### "—" + "La" (14 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —La carta es para mañana —me dice Ernesto—.
  - —La clase va bien —me dijo—.
  - —La comida es para ti, porque hoy vas a nadar —me dijo.

### "—" + "Soy" (14 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Soy Adrián —le dije—.
  - —Soy Alba —me dijo—.
  - —Soy Damián —me dijo—.

### """ + "dijo" (13 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Cuac, cuac," dijo el pato.
  - "Dios es nuestra salvación," dijo el sacerdote.
  - "En mi vida he leído un libro" dijo Tom.

### "al" + """ (13 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ahora vamos al "Comando Tercero".
  - Carajo, ¿esto no era para apoyar al "calavera"?
  - Casi olvido al "Vengador."

### "dice" + ":" (13 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Aquí dice: «Joaquín».
  - Después de comer, papá me dice:
  - Después, todo el mundo puede leer lo que dice: «La sopa de Ramiro es la mejor de la ciudad».

### "dije" + """ (13 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Dijiste papá te llamó, así que dije "huh".
  - Le dije "buenas noches".
  - Me levanté y le dije "Excelente, ya se ha divertido." y quise marcharme.

### "llamado" + """ (13 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Aman, me ha llamado "nena".
  - Así que lo he llamado "Heathcliff", como mi hermano fallecido.
  - Chatur era llamado "Silenciador".

### "papá" + "—" (13 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Es un monstruo —me dice papá—.
  - —Está bien —dice papá—.
  - —Mamá todavía está en la ciudad —me dice papá—.

### "," + ""¿" (12 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Con la más profunda ternura dijo ella, "¿Estás bien?"
  - Debes preguntarte a ti mismo, "¿Por qué creo lo que yo creo?"
  - Dices, "¿perritos calientes?"

### "digas" + """ (12 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Me entristece que digas "eres un principiante y siempre lo serás".
  - No digas "debe estar esperando".
  - No digas "odio".

### "mi" + """ (12 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Es mi "guardaespaldas", lo Ilamo Rolf.
  - Está bien, si no tiene miedo, vamos a "chazar" con mi "chupín".
  - He perdido mi "gilli".

### "¿" + "Cómo" (12 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Cómo la distinguirás?
  - ¿ Cómo lo sabes?
  - ¿ Cómo pretende hacerlo?

### "¿" + "verdad" (12 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Hay epidemia, ¿ verdad?
  - Las rosas son las que más le gustaban, ¿ verdad?
  - No eres camionero, ¿ verdad?

### "—" + "En" (12 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —En el café.
  - —En el coche.
  - —En el teléfono.

### "—" + "Ya" (12 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Ya lo sé —le digo—.
  - —Ya lo sé, papá.
  - —Ya lo sé, y es una buena madre.

### """ + "para" (11 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Cabo" para ti no, Vince.
  - "Shondesh" para Devdas.
  - Doble "lagaan" para toda la provincia.

### """ + "por" (11 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Así que, ¡yo merezco mucho de "aquellos" por muchos "estos" que he dado!
  - Es inaceptable lo que sienten los niños "queer" por culpa de los reaccionarios.
  - Lo llaman "el poeta del pueblo" por algo.

### """ + "se" (11 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Chatarra" se queda corto.
  - "Memsahib" se llama Elizabeth.
  - A menudo a la palabra "teoría" se le da un mal uso.

### """ + "¡" (11 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "ARMADO" ¡Están furiosos!
  - "El terror en nuestra ciudad se ha cobrado una nueva víctima" ¡Hable más alto!
  - "Hilo papalote, hilo" ¡Chinga!

### "Joe" + """ (11 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Deseo presentarle a Joe "Descalzo" Jackson.
  - Excepto a Joe "Descalzo".
  - Joe "Descalzo" Jackson regresará a jugar.

### "Y" + """ (11 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Y "Negrita" en algo juvenil, más juguetón.
  - Y "buma".
  - Y "gracias a Dios", como se suele decir.

### "decía" + """ (11 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ella casi decía "no sé".
  - Entonces no se decía "joderla".
  - Había un cartel que decía "No pisar el césped".

### "—" + "A" (11 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —A la calle Luna, por favor —me dijo.
  - —A mi bebé no le gusta esto.
  - —A mi casa.

### "—" + "Muy" (11 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Muy bien —dice Alicia—.
  - —Muy bien —dice Clara—.
  - —Muy bien —dice Dora, y abre la puerta azul.

### """ + "está" (10 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Chef" está diseñado para hacer lucir a los programas como recetas de cocina.
  - "Nosotros" está bien, "comer" ¿cuál es el pretérito perfecto?
  - "Peligroso" está exagerando, Sr. Müller.

### """ + "me" (10 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Alfa" me lo gané porque fui la mejor de mi promoción.
  - "Isabel" me llama.
  - "Tal cual" me la imaginaba.

### "-" + "¿" (10 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ella solía ser una tabla - ¿Cuándo fue que se vino tan grande?
  - Eran Sara y Je- ¿Estaban Sara y Jessica allí?
  - Espera, ¿está- ¿Lo eres?

### "Dora" + "—" (10 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Buenos días —dice Dora—.
  - —El año pasado, antes de usted, estuve sola un mes —dice Dora—.
  - —Lo sé —dice Dora—.

### "La" + """ (10 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La "Doncella del Clima" era como una chamán, ¿verdad?
  - La "Mona Lisa" tiene una hermana.
  - La "Pierna Peluda" que salta, ¡Sería un éxito en Luanda!

### "Pepe" + """ (10 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Oye, es Pepe "El Toro".
  - Pepe "El Toro" es inocente.
  - Pepe "El Toro" está perdido, hay demasiadas pruebas en su contra.

### "ella" + "—" (10 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¡Eso no es nada! —dice ella—.
  - —Está bien —dice ella—.
  - —La gente que va a verlo está triste —dice ella—.

### "qué" + """ (10 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Entonces, ¿de qué "tipo" parezco?
  - Mira nomás qué "mobilario" tan padre.
  - ¡Ah qué "Torito"!

### "su" + """ (10 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cada centinela nuestro tiene uno cubano del otro lado, su "espejo".
  - Haga un análisis de sangre a su "esposa".
  - Mire le traje su "cuelga".

### "—" + "Mi" (10 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Mi hermano puede estar aquí conmigo.
  - —Mi hermano quiere vivir en la ciudad, y para eso necesita dinero.
  - —Mi hija, la princesa Alba, ya no está en casa —me dijo—.

### "—" + "Papá" (10 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Papá dice que no —me dice—.
  - —Papá me dijo que le gusta mucho hablar con ella.
  - —Papá, aquí tienes tu dinero —le dice—.

### """ + "-" (9 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Esta conversación nunca ocurrió." - "¿Qué conversación?"
  - "Te amo" - Nunca podría decir algo así.
  - "¡¡Tu ejército es impotente frente al mío!!" -rió él.

### """ + "con" (9 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Esa gente diría "Te quiero" con un ligero tartamudeo.
  - Está bien, si no tiene miedo, vamos a "chazar" con mi "chupín".
  - La persona saludó a Bill, mientras éste mezcló "Qué tal" con "Cómo va".

### "conocer" + "te" (9 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Bueno, es un placer conocerte, Judy.
  - Encantado de conocerte a ti también.
  - Encantado de conocerte, Hodaka.

### "di" + """ (9 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Dale uno a cada uno de ellos y di "Gracias", ¿entendido?
  - Eso, di "papá".
  - La próxima vez di "por favor".

### "diga" + """ (9 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cuando diga "YA" voltearán y dispararán a Chicó.
  - Cuando diga "tres" tus manos quedarán inmóviles.
  - Entonces diga "ah".

### "digo" + """ (9 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cuando digo "nosotros" no quiero decir "tú también".
  - Dice que siempre digo "sí", y tú me educas en un ambiente "no".
  - Entonces, cuando te digo "pasala", es pasala.

### "no" + """ (9 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Keiko" significa "la suertuda", no "la suerte".
  - "Para una solución total", no "para una solución final".
  - Bueno, en realidad no "dice" nada.

### "nombre" + """ (9 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ahora odio el nombre "Tom".
  - Debes dejar el nombre "Bolsón" atrás.
  - Ha dicho el nombre "de ella".

### "ser" + """ (9 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El ser "play" acaba en donde empieza la intolerancia.
  - En realidad siempre quise ser "Tereza Victória".
  - Podría ser "Pixan."

### "él" + "—" (9 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Soy Joaquín —dice él—.
  - —Busco mi cartera —dice él—.
  - —Eso no está bien —dice él—.

### "—" + "Me" (9 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Me duele mucho la pierna —me dice—, y no puedo caminar más.
  - —Me encanta, hijo —dice ella—.
  - —Me gusta la gente como usted —dice Joaquín.

### "—" + "respondió" (9 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Es mucho más de lo que Dracosson les pagaría —respondió.
  - Hacer una entera lleva una eternidad —respondió—.
  - La historia no es del todo descabellada —respondió Sparhawk.

### "—" + "respondí" (9 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Además de su paga, claro —respondí.
  - El ocio, después —respondí—.
  - Lo hago cuando salgo de casa —respondí.

### """ + "al" (8 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Con "r" al final.
  - Decirle "sí" al futuro significaba decirle "adiós" a mi papá, para siempre.
  - El "hombre" al que viste es en realidad una mujer.

### """ + "fue" (8 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Eso" fue malo.
  - "Helga" fue uno.
  - "Hoess" fue el otro.

### "," + "'" (8 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ella siempre dijo, 'Cásate, cásate con alguien grande.'
  - Le dije, 'Has buscado abajo del respaldo del sofá?'
  - Le he dado el nombre de Génesis, 'Nacimiento'.

### "Diego" + "—" (8 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Bruno está arriba —me dice Diego—.
  - —Es verdad —dice Diego—.
  - —Está bien —me dice Diego—.

### "Dije" + """ (8 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Dije "buenas noches" a mis padres y me fui a dormir.
  - Dije "como un hijo".
  - Dije "error", pero fue casi un crimen.

### "Dijo" + """ (8 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Dijo "Pa".
  - Dijo "mamá".
  - ¿Dijo "Ah", "Oh", o fue simplemente un gemido?

### "Gaspar" + "—" (8 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Entonces, en la ciudad, voy a hablar con la policía —dijo Gaspar—.
  - —De acuerdo —dijo Gaspar—.
  - —El niño dijo la verdad —dijo Gaspar—.

### "Un" + """ (8 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Un "arma-pedos".
  - Un "calavera", carajo.
  - Un "heil" pequeñito.

### "dices" + """ (8 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ahora se supone que dices "presente", Carson.
  - Debes meses y ni siquiera dices "buenos días".
  - Les gusta cuando dices "Alá el akbar" y todo eso.

### "ese" + """ (8 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Eh, Rubio, ¿no es ese "Ojos de Ángel"?
  - Ese pacto, vienes una y otra vez con ese "pacto".
  - Fue ese "por favor" el que recuerdo.

### "llamamos" + """ (8 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - A John, el chico más alto de nuestra clase, le llamamos "Don Alto".
  - En los barcos, lo llamamos "mal de ojo".
  - Las llamamos "the nails".

### "lo" + """ (8 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ah, excepto por lo "verdadero", el resto está bien.
  - Desde mañana no lo "haremos" en ninguna parte.
  - En Estados Unidos, cuando alguien es despedido, se dice que lo "decapitaron".

### "mamá" + "—" (8 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Eso no está bien —me dice mamá—.
  - —Está bien —me dice mamá—.
  - —Muy bien —me dice mamá—.

### "por" + """ (8 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Dejando de lado lo extrasensorial, ¿qué entiende por "vibraciones"?
  - Doctor qué se hace por "la paralítica".
  - El nombre empezaba por "A".

### "¿" + "Quién" (8 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Quién apuesta por mí?
  - ¿ Quién es esa cualquiera?
  - ¿ Quién es ese hombre?

### "—" + "De" (8 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —De acuerdo —dice Ana—.
  - —De acuerdo —dice la jefa—.
  - —De acuerdo —dijo Gaspar—.

### """ + "Jackson" (7 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Deseo presentarle a Joe "Descalzo" Jackson.
  - Joe "Descalzo" Jackson regresará a jugar.
  - Joe "Descalzo" Jackson, los White Sox, todos.

### """ + "del" (7 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Bienvenidos al crucero "Bosque" del Yangtze.
  - El "y" del cuatro.
  - El "y" del dos.

### """ + "era" (7 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Christie Love" era una serie de Pam Grier, pero sin Pam Grier.
  - Cuando era niño, era tan pobre que pensaba que "No se vende" era una marca.
  - De todas formas "la fecha de caducidad" era de hace dos meses.

### """ + "son" (7 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Castillo", "volante" y "tren" son polisémicos.
  - "Cielo" y "corazón" son palabras de cariño en español.
  - "Oso", "ojo", "ala", "Ana", "Oto" y "anilina" son palíndromos.

### """ + "tiene" (7 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Adiós a mi concubina" tiene una larga historia.
  - "Führer" tiene otras connotaciones.
  - El "tipo" tiene un nombre que usted sabe.

### "'" + "y" (7 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Di 'buenas noches' y vete a tu casa.
  - Di 'por favor' y lo haré.
  - Esa es la de 'impulso' y esa también.

### "-" + """ (7 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "¿Es la primera vez que usted está aquí?" - "Sí, es mi primera visita."
  - "¿Estás trabajando?" - "No, estoy solamente estudiando."
  - "¿Lo podemos arreglar?" - "No, ¡está jodido!"

### "-" + "¡" (7 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Bueno, cuando hablamos de aplicar la última tecnología en aviación - ¡Mira aquí!
  - Epa, hijo de- ¡ouch!
  - Llámalo un abismo - ¡Qué profundo que es!

### "Alba" + "—" (7 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —El dragón es muy bueno —me dijo Alba—, pero no sabe cocinar.
  - —El rey cree que el dragón se llevó a su hija —le dije a Alba—.
  - —Estoy muy bien aquí —dijo Alba—.

### "Con" + """ (7 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Con "La divina comedia".
  - Con "M" mayúscula, y una enorme tilde para marcar bien el acento.
  - Con "Y".

### "Dijiste" + """ (7 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Dijiste "Mala suerte".
  - Dijiste "a las doce en punto, donde siempre".
  - ¡Dijiste "Convención Emerald de Casas Rodantes"!

### "Ernesto" + "—" (7 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —La carta es para mañana —me dice Ernesto—.
  - —Lo siento mucho —dice Ernesto—.
  - —No puedo —dice Ernesto—.

### "Ramón" + "—" (7 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Está bien —dice Ramón—.
  - —Lo sé —dice Ramón—.
  - —No me voy —dice Ramón—.

### "Significa" + """ (7 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Significa "Nunca Jugar".
  - Significa "Sinceridad".
  - Significa "cómo estás".

### "llamaba" + """ (7 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Clara lo llamaba "la cárcel".
  - Cuando yo tenía tu edad, la televisión se llamaba "libros".
  - El periódico se llamaba "Pif el Perro", y no "Hercule el Gato".

### "llamaban" + """ (7 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Al padre de mi padre le llamaban "El Carnaza".
  - Cuando era joven la llamaban "L"isola Dove si è lnfranto L"Arco baleno".
  - La llamaban "El Diamante Deslumbrante".

### "llamar" + """ (7 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - A unos cactus los hispanohablantes los suelen llamar "cojines de suegra".
  - Dando origen a una conciencia que puedo llamar "yo".
  - Me iban a llamar "Brush" Carter.

### "llames" + """ (7 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No les llames "maricones" a los gays.
  - No les llames "trolos" a los gays.
  - No me llames "Paul".

### "más" + """ (7 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Me gusta más "Indiana".
  - Nos gusta más "Aquarius".
  - Prefiero más "Bobbi", señor Euclides.

### "verdad" + ":" (7 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Era verdad: ella es de la policía.
  - Era verdad: en la cocina había una señora.
  - Es una pulseada de verdad: él quiere ganar, y yo también.

### "—" + "Ahora" (7 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Ahora Elena parece feliz—.
  - —Ahora estoy muy bien —me dijo—.
  - —Ahora la tiene el espía.

### "—" + "Bueno" (7 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Bueno —dice Lola—.
  - —Bueno —me dice—.
  - —Bueno, ya sabes quién es Teresa.

### "—" + "Hay" (7 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Hay agua abajo —le dije—.
  - —Hay gente sin agua en la ciudad —le digo—.
  - —Hay huellas de una sola persona —dice Germán—.

### "—" + "Quiero" (7 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Quiero el pueblo en la montaña —digo—.
  - —Quiero estar más tiempo en casa —le digo.
  - —Quiero hablar con ella.

### "—" + "Un" (7 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Un hombre muy bueno.
  - —Un hombre que se llama Damián.
  - —Un minuto no es suficiente —dijo Noemí—.

### "—" + "Usted" (7 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Usted debe de ser Damián —me dijo—.
  - —Usted es el mejor —me dice Marcos—.
  - —Usted no es mayor, y no tiene bebé.

### "—" + "Y" (7 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Y a mí no me gusta dormir con Bruno —dice Clara.
  - —Y ahora, ¿todo muy corto?
  - —Y era todo el dinero que tenía.

### "—" + "digo" (7 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Fue Óscar —digo—.
  - —No voy a votar —digo—.
  - —Quiero el pueblo en la montaña —digo—.

### """ + "cuando" (6 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No uses "descubrir" cuando quieres decir "inventar".
  - Solía llamarte "gitlee" cuando éramos niños.
  - Te tienes que ver "vergas" cuando bailes en el metro.

### """ + "también" (6 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Loco Qiang" también se queda fuera, ¿no?
  - "Twin Flames" también la cantó.
  - Con "c" también empieza Chuni.

### "Alicia" + "—" (6 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Sí, es verdad —dice Alicia—.
  - —Es para ti —dice Alicia—.
  - —Eso es —dice Alicia—.

### "Amparo" + "—" (6 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Era un buen hombre —dice Amparo—.
  - —Señora —le digo a Amparo—, el día de la boda, ¿se cayó el anillo en la sopa?
  - —¡Sí! —dice Amparo—.

### "Ana" + "—" (6 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —De acuerdo —dice Ana—.
  - —Gracias por la foto —me dice Ana—.
  - —Gracias por todo —me dice Ana—.

### "Clara" + "—" (6 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Diego, te quiero —dice Clara—.
  - —Es verdad —dice Clara—.
  - —Muy bien —dice Clara—.

### "Cómo" + """ (6 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Cómo "Jacú" se hizo rico?
  - ¿Cómo "Terry-Torio"?
  - ¿Cómo "a quién"?

### "Di" + """ (6 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Di "Ah".
  - Di "papá".
  - Di "por favor" y lo haré.

### "Dice" + """ (6 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Dice "Setsuko".
  - Dice "depósito de agua".
  - Dice "hola" y él dispara.

### "Firulais" + "—" (6 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¿Al trabajo? —dice Firulais—.
  - —Desde hoy —dice Firulais—.
  - —Porque te vas todo el día —dice Firulais—.

### "Lalo" + "—" (6 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Está bien —dice Lalo—.
  - —Gracias —dice Lalo—.
  - —Lo entiendo —dice Lalo—.

### "Pilar" + "—" (6 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —El examen me salió mal —dice Pilar—.
  - —La verdad, por favor —dice Pilar—.
  - —No sé si me salió bien el examen —dice Pilar—.

### "Tomás" + "—" (6 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Está bien —dijo Tomás—.
  - —Gracias —me dijo Tomás—.
  - —Sí, eso es lo que quiero —dijo Tomás—.

### "dicen" + """ (6 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Es por eso que le dicen "Pájaro".
  - Los budistas nos dicen "la vida es un mar de amargura".
  - Me dicen "Derek".

### "el" + ""lagaan" (6 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cancelaré el "lagaan" de los dos próximos años.
  - Dijo que podría cancelar el "lagaan" tres años.
  - Entonces, ¿tu abuela pagará el "lagaan"?

### "está" + """ (6 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ahí está "la tísica", ve a correrla tú.
  - Entonces, ¿dónde diablos está "seguro"?
  - Hasta entonces, aquí está "Roobaroo".

### "gritó" + """ (6 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El abogado defensor se puso en pie de un salto y gritó "¡Protesto!".
  - Él gritó "¡fuera!".
  - Él gritó "¡sal!".

### "jefa" + "—" (6 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —De acuerdo —dice la jefa—.
  - —El trabajo es para usted, si lo quiere —me dice la jefa—.
  - —¡Muy bien! —dice la jefa—.

### "las" + """ (6 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Eres un miembro de las "Dagas Voladoras".
  - No a todos los ingleses les gustan las "fish and chips".
  - Sospechamos que una de las bailarinas es miembro de las "Dagas voladoras".

### "llamarme" + """ (6 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ahora tienes que llamarme "mamá".
  - Así que puedes llamarme "Comandante".
  - No me dé la razón y deje de llamarme "muchacha".

### "llamo" + """ (6 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Al computador lo llamo "Tim".
  - En el último mes desarrolló un fraude al que llamo "el flotador".
  - La llamo "A a la Z" porque todo empezó y terminó con ella.

### "mujer" + "—" (6 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¡Lo siento! —dijo la mujer—.
  - —Buenos días —me dijo una mujer—.
  - —Dos frascos es mucho —dijo la mujer—.

### "son" + """ (6 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Benitez, ¿quiénes son "ustedes"?
  - No son "tarjetas".
  - No son "únicos".

### "ver" + """ (6 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Acabo de ver "Sol del desierto".
  - Fernando tiene muchas ganas de ver "Tiburón".
  - Fuimos a ver "Náufrago".

### "¿" + "Quieres" (6 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Quieres darme un aventoncito a casa de mi hermano?
  - ¿ Quieres echarle un pulso a Jugovich?
  - ¿ Quieres oír un tren?

### "—" + "Eso" (6 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Eso es que no.
  - —Eso es —dice Alicia—.
  - —Eso no es verdad.

### "—" + "Tú" (6 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Tú eres mejor que Marcos, papá —me dice.
  - —Tú eres nuestro amigo —dice ella—.
  - —Tú también eres muy importante para mí —dice Diego—.

### """ + "aquí" (5 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Agrega "Judío" aquí.
  - Busca "Radio venceremos" aquí.
  - Hay muchas "A" aquí.

### """ + "como" (5 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Hoy el maestro escogió "la cultura china" como tema.
  - Hágale preguntas que requieran "sí" o "no" como respuesta.
  - No debería haber usado la palabra "contraseña" como contraseña.

### """ + "pero" (5 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Dicen que "en la historia registrada" pero ¿cuándo comenzaron los registros?
  - Hay una palabra con una "a" pero no se pronuncia.
  - Nuestro amor no era "seguro" pero no era algo tonto.

### """ + "suena" (5 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Matar al maldito Mike" suena genial.
  - "Shmul" suena bien.
  - "Todo sobre Eva" suena raro.

### """ + "todo" (5 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Bambino" todo el día puesto y unas tapas para morirte.
  - No "verga, verga" todo cuando hables.
  - Puedes "verlo" todo escuchando.

### """ + "viene" (5 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Aardvark" viene del afrikáans, y significa literalmente "cerdo hormiguero".
  - "Criterio" viene del latín, "criterium."
  - "Occident" viene del verbo latino "occido", que significa "mato".

### "Decir" + """ (5 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Decir "no podemos tomar esa ruta", aunque supiera que habría que tomarla.
  - Decir "no" es lo único que no puedo decir.
  - Decir "siempre" o "nunca" desinfla las afirmaciones.

### "Germán" + "—" (5 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —El dinero del hotel lo tenía yo —le dice Germán—.
  - —Fue Vidal —dice Germán—.
  - —Hay huellas de una sola persona —dice Germán—.

### "Leo" + "»" (5 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - No puede decir «Leo».
  - Pero no me dijo «Leo».
  - ¡El monstruo no puede decir «Leo»!

### "Ricardo" + "—" (5 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Al final hiciste lo correcto —me dice Ricardo—.
  - —El día de la boda, el anillo se me cayó en la sopa —dice Ricardo—.
  - —Espera —me dice Ricardo—.

### "Simón" + "—" (5 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —El lunes me caí en la escalera —dice Simón—, y todavía me duele mucho una mano.
  - —Mi madre estaba enferma —dice Simón—.
  - —Yo también lo siento —dice Simón—.

### "Son" + """ (5 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Son "Imperiales".
  - Son "camioneros".
  - Son "dados", cariño.

### "Tu" + """ (5 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Tu "chorreada".
  - Tu "tadka daal" favorito, "aloo ki sabzi" y "kheer".
  - ¡Tu "pico", Antillano, es lo que el cartero vio!

### "Una" + """ (5 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Una "actuación especializada".
  - Una "amiga".
  - Una "mujer con pelotas" arruina a cualquier caballero.

### "canción" + """ (5 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Es como una escena de la canción "Enka".
  - Esta canción "en la ciudad" suena todo el tiempo.
  - La canción "The Face I Miss" de tu diario, será la señal.

### "dijiste" + """ (5 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Me dijiste "gallito".
  - ¿ A quién le dijiste "rata"?
  - ¿En serio dijiste "fulminar"?

### "esa" + """ (5 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Canta country, rock, clásico, como esa "Ave María".
  - No sé de qué se trata esa "memoria visual".
  - Pero lo que cuenta es esa "cosa".

### "escribe" + """ (5 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Lón", ¿cómo se escribe "lón"?
  - No se escribe "desgraciado" porque sí.
  - ¿Cómo se escribe "Rubita"?

### "feliz" + "—" (5 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - No parecía un hombre feliz—.
  - —Ahora Elena parece feliz—.
  - —Entonces, escucha mi canción —dice ella, muy feliz—.

### "jefe" + "—" (5 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Entonces no hay dinero —dice mi jefe—.
  - —No —dice el jefe—.
  - —¡Es lo mejor que has hecho! —dice mi jefe—.

### "llamada" + """ (5 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Existe una droga llamada "Timing" un supresor del sueño.
  - Hay una canción de Baz Luhrmann llamada "Filtro Solar".
  - Tom compró una así llamada "piedra mágica".

### "llamarlo" + """ (5 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - O podrías llamarlo "Estás en un lio, Judío".
  - Podría llamarlo "El final de un amor".
  - Solían llamarlo "Puntería Brown".

### "llamas" + """ (5 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Haz lo que llamas "lo del trapo mojado".
  - Le llamas "Willy" y de repente es una persona que tiene mamá.
  - ¿A eso le llamas "castigo"?

### "llame" + """ (5 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Entonces, no los llame "Ottos".
  - Estar en una banda que se llame "Buzzcocks".
  - Nadie quiere ir a un club que se llame "Brocheta de Pollo".

### "llamó" + """ (5 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Pero creo que lo llamó "Emperador" o algo así.
  - Se llamó "Tienen Cuatro Pulgares".
  - Te llamó "Excelencia", desobedeciendo las órdenes de Garibaldi.

### "rey" + "—" (5 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —No lo sé —dijo el rey—.
  - —Pero necesitamos su dinero —dijo el rey—.
  - —Porque es un dragón —dijo el rey—, y yo tengo miedo.

### "se" + "pa" (5 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Dime algo que no sepa.
  - No dejes que nadie sepa que estoy aquí.
  - No me digas que no hay nadie que no sepa usar las cuádruples negaciones.

### "sus" + """ (5 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - A sus "amigos".
  - Debo haber dicho sus "cuartos traseros".
  - Eran sus "Perritas de Diamante".

### "¿" + "Cuál" (5 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Cuál "amor"?
  - ¿ Cuál banda?
  - ¿ Cuál tocayo?

### "—" + "Aquí" (5 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Aquí el faro —le digo—.
  - —Aquí está el dinero —me dice Rubén—.
  - —Aquí está lo más importante que perdió —me dijo—.

### "—" + "Buenos" (5 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Buenos días —dice Dora—.
  - —Buenos días —dice—.
  - —Buenos días —me dijo una mujer—.

### "—" + "Claro" (5 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Claro que sí —le digo.
  - —Claro que sí —le dije.
  - —Claro que sí.

### "—" + "Fue" (5 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Fue Vidal —dice Germán—.
  - —Fue en el agua.
  - —Fue maravilloso —me dice—.

### "—" + "Hoy" (5 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Hoy es la fiesta —me dijo—.
  - —Hoy fue un día muy feliz.
  - —Hoy no puedo ir a casa —le digo—.

### "—" + "Señora" (5 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Señora —le digo a Amparo—, el día de la boda, ¿se cayó el anillo en la sopa?
  - —Señora —le digo—, no somos los amigos de su hermano.
  - —Señora, Ricardo quiere pedir perdón por lo de la sopa —le digo.

### "—" + "Si" (5 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Si dice la verdad, puede perder el trabajo —dijo Irene.
  - —Si nadie sabe quién fue, Felipe puede volver a casa —dice la jueza.
  - —Si no sabes nadar, tienes que decir que no.

### """ + "la" (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cuando los "carabinieri" la mataron estaba apretujada contra Antonio Canepa.
  - Los periódicos a menudo "adaptan" la verdad.
  - Que Rosario escribiera "Tarttalo" la conecta con el inductor de los otros casos.

### """ + "lo" (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Lo siento" lo arregla todo.
  - Es hora de enseñarle a tu "madre" lo que eres realmente, Howl.
  - No te "interesa" lo que los demás crean.

### """ + "preguntó" (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "¿De verdad quieres eso?" preguntó el pequeño conejo blanco.
  - "¿El vive con una princesa?" preguntó Gerda.
  - "¿Por qué?" preguntó la hija, un poquitín irritada.

### """ + "una" (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Hoy "asesiné" una botella de cerveza.
  - ¡"Hermano" una mierda, Dinho!
  - ¿"Pimpear" una bici?

### """ + "ya" (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Diciendo "lo siento" ya está solucionado, ¿no?
  - El show "Qué Grosero, Viejo" ya no existe.
  - Pero desde "Papa Don't Preach" ya no.

### "," + "«" (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ah, «Family Feud».
  - Como dice el adagio, «aquello en lo que te enfocas crece».
  - «Puedo escribir que no», escribe Marta, «pero no quiero pelear contigo.

### "." + """ (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Tom nos ayudará mañana". "Yo no contaría con ello."
  - "Tom, apúrate". "¡Ya voy!"
  - "Yo soy el Espíritu de la Navidad Presente," dijo la aparición. "¡Mírame!"

### ";" + """ (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Llegó la prensa sensacionalista; "Entierra viva a su mujer en Ciudad de Dios."
  - No lo sé; "mates".
  - Y pensé; "Este tipo de São Paulo la ha cagado."

### "Bhuvan" + """ (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Bhuvan "Bhaiyya."
  - Se quedó prendada de Bhuvan "Bhaiyya."
  - ¡Allí está, Bhuvan "Bhaiyya"!

### "Busca" + """ (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Busca "Cherry Cherry".
  - Busca "Radio venceremos" aquí.
  - Busca "idiota" en Wikipedia, y adivina qué.

### "En" + """ (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - En "Cenci", cerca del panteón.
  - En "EL" tipo.
  - En "Ramona".

### "Isar" + """ (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Isar "Kaka," tres meses es suficiente.
  - Isar "Kaka," ¡no te entrometas!
  - ¿Qué puedo hacer, Isar "Chacha"?

### "Iván" + "—" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Gracias —dijo Iván—.
  - —Pero hay algo más importante —dijo Iván—.
  - —Por la noche siempre estoy aquí —dijo Iván—.

### "Joaquín" + "—" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Hay mucho dinero —dice Joaquín—.
  - —Sí, vamos —dice Joaquín—.
  - —¡Sí, es mi cartera! —dice Joaquín—.

### "Noemí" + "—" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Porque el agua está muy fría —me dijo Noemí—.
  - —Un minuto no es suficiente —dijo Noemí—.
  - —¡Más rápido! —me dijo Noemí—.

### "Pero" + """ (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Pero "amar", solo una vez.
  - Pero "lleganos", lo "prometinos" y lo "cumplinos."
  - Pero "tú" carece de sentido ahora.

### "Qué" + """ (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Qué "calorazo" hace.
  - ¡Qué "mamita"!
  - ¿Qué "Confía en mí"?

### "Ramiro" + "—" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Es verdad —dice Ramiro—.
  - —Los dos —dice Ramiro—.
  - —¡Eso no es verdad! —me dice Ramiro—.

### "Rubén" + "—" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Es tu dinero —me dice Rubén—.
  - —Aquí está el dinero —me dice Rubén—.
  - —Gracias —me dice Rubén—.

### "Ruiz" + "—" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Bueno —dice el señor Ruiz—.
  - —Lo siento mucho —dice el señor Ruiz—.
  - —¿Su perro habla? —dice el señor Ruiz—.

### "Sofía" + "—" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¿Mañana? —dice Sofía—.
  - —Siempre es el trabajo —dice Sofía—.
  - —¡Habla exactamente como tú! —me dice Sofía—.

### "Vega" + "—" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Hola, Damián —dijo Vega—.
  - —No lo tengo —dijo Vega—.
  - —Ya no —dijo Vega—.

### "Vidal" + "—" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - No —dice Vidal—.
  - —En mi habitación también —dice Vidal—.
  - —Gracias —me dice Vidal—.

### "abuela" + "—" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Lo siento mucho —me dice mi abuela—.
  - —Sí —dice mi abuela—.
  - —¡Hola a todos! —dice la abuela—.

### "capitán" + "—" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Buenas noches, señora —dice el capitán—.
  - —Gracias, señora —dice el capitán—.
  - —Hace meses que no como tan bien —dice el capitán—.

### "decimos" + """ (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - A ese color le decimos "azul medianoche".
  - Cuando nos vamos a dormir decimos "buenas noches".
  - Por eso decimos "ella".

### "decirle" + """ (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Decirle "sí" al futuro significaba decirle "adiós" a mi papá, para siempre.
  - Eso es tan obvio que ni siquiera pienso decirle "obvio".
  - Ser una forma de decirle "Jódete" al viejo, supongo.

### "diciendo" + """ (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Estoy diciendo "por supuesto" demasiadas veces, ¿verdad?
  - La gente no va por la calle diciendo "¡Hoy voy a tener relaciones sexuales!".
  - ¿Está diciendo "violación"?

### "diría" + """ (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Bueno, yo no diría "y esas cosas".
  - Esa gente diría "Te quiero" con un ligero tartamudeo.
  - ¡Qué diría "lo siento, cariño"!

### "escribió" + """ (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Como lema, ella escribió "mejor morir joven que hacerse viejo" en su moto.
  - Darwin escribió "El origen de las especies".
  - ¿Quién escribió "El Príncipe"?

### "gato" + """ (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La vaca hace "muuu" y el gato "miau".
  - Llamé al gato "Tama".
  - Mi hermano llamó a su gato "Hanako".

### "grupo" + """ (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Las alas", del grupo "Nautilos".
  - El grupo "Nautilos" canta.
  - Es un estúpido, sólo escucha al grupo "Nautilos".

### "hermana" + "»" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Le dije: «Si te vas, ya no eres mi hermana».
  - Por eso te dije que no: «Si te vas a la ciudad, ya no eres mi hermana».
  - Un día me dijo: «Ya no eres mi hermana».

### "hombre" + "—" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Escucha —dice el hombre—.
  - —Sofía no puede ir en el coche —dice el hombre—.
  - —Sí, sí —dice el hombre—.

### "inspector" + "—" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Está bien —me dijo el inspector—.
  - —Gracias por decir la verdad —me dijo el inspector—.
  - —¿No sabe hablar francés? —dijo el inspector—.

### "jueza" + "—" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Entonces, ¿quién fue? —dice la jueza—.
  - —Es muy importante —dice la jueza—.
  - —Muy bien —dice la jueza—.

### "mismo" + ":" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Casi siempre dice lo mismo: «Nada que contar».
  - Cuando viene alguien sin agua, siempre es lo mismo: «No es mi trabajo».
  - Desde entonces, todos los días es lo mismo: por la mañana sólo tienes en la cabeza las cosas de antes.

### "mí" + ":" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - En la cama de papá hay una carta para mí:
  - En la mesa hay una carta para mí:
  - Es mejor para mí: siempre sé que él es mi hermano, y no tengo que tener miedo.

### "palabras" + """ (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Intenté no pensar en las palabras "carne cauterizada".
  - Las palabras "libro" y "mesa" son sustantivos comunes.
  - Las palabras "veneno" y "poción" son afines.

### "película" + """ (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Como en la película "Anaconda".
  - Cuando era pequeño, tenía muchas ganas de ver la película "Tiburón".
  - Gracias por enviarme el enlace de compra para la película "El padrino".

### "soy" + """ (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ahora soy "Glinda."
  - Yo soy "gay".
  - ¡Por suerte soy "vegetariano" o te comería!

### "tal" + """ (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿O qué tal "El Resfrió de los Judíos"?
  - ¿Qué tal "CLAY"?
  - ¿Qué tal "las colinas reviven entonando el contrapunto"?

### "¿" + "Cuánto" (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Cuánto le pidió usted a la agiotista?
  - ¿ Cuánto quiere por ella?
  - ¿ Cuánto valdrá?

### "¿" + "Que" (4 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Que es tu tipo Pepe "El Toro"?
  - ¿ Que está enferma, Chachita?
  - ¿ Que los pobres no somos también sus hijos?

### "Óscar" + "—" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Era para mis hijos —dice Óscar—.
  - —Gracias —dice Óscar—.
  - —Gracias —me dice Óscar—.

### "—" + "Clara" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Clara dijo lo mismo —me dice.
  - —Clara no puede dormir con Bruno en la cama.
  - —Clara se lo dijo a su madre, y yo estaba en la puerta.

### "—" + "Creo" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Creo que es hablar con la gente —dice Paco.
  - —Creo que sí.
  - —Creo que sí… Pero no lo sé.

### "—" + "Este" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Este dinero es de Vargas —me dijo—.
  - —Este hombre se va con nosotros a la cárcel —dice.
  - —Este niño estaba en la cocina —le dije.

### "—" + "Estoy" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Estoy aquí con ella todos los días —me dice—.
  - —Estoy muy bien aquí contigo.
  - —Estoy muy bien aquí —dijo Alba—.

### "—" + "Mañana" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Mañana no va a haber música, porque no va a haber nadie aquí —dice ella.
  - —Mañana sí.
  - —Mañana también hay pollo.

### "—" + "Pues" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Pues aquí hay trabajo para los dos.
  - —Pues el dinero no es para ustedes.
  - —Pues puede hablar por teléfono todo el día.

### "—" + "anunció" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Ahora, claro, ya falleció —anunció.
  - Esta vez no te vas a escapar —anunció—.
  - Las fracturas de las piernas son limpias —anunció Agatha—.

### "—" + "contesté" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - A la mayoría de estas ideas jamás se me habrían ocurrido —contesté—.
  - Es todo lo que tengo —contesté—.
  - Siempre les doy a las personas la oportunidad de explicarse —contesté.

### "—" + "contestó" (4 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Esas tinturas sí que dieron resultado —contestó.
  - Pero ella insistió mucho —contestó.
  - Sus preguntas debe dirigirlas a la Señora de los Barcos —contestó.

### """ + "." (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "El Martillo está suelto y en camino a Baktan Cross" .
  - "Porque no son necesarios" .
  - Ella, eh, dijo, "Quizá somos demasiado diferentes" .

### """ + "Graham" (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Moonlight" Graham.
  - Significa que vamos a Minnesota a buscar a "Moonlight" Graham.
  - ¿Es usted "Moonlight" Graham?

### """ + "Ray" (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Le llamaban "Sólo" Ray.
  - No quedaban buenos apodos y se quedó con "Sólo" Ray.
  - ¿Y el chico de "Sólo" Ray?

### """ + "estaba" (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Descabellado" estaba escrito en una especie de lengua obsoleta.
  - Cada "Comando" estaba en un ala aislada.
  - El "kheer" estaba realmente rico.

### """ + "pensó" (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Híjole, qué chambón," pensó ella.
  - "No estoy seguro que me gusten esos profiteroles" pensó solemnemente.
  - "Ya está" pensó él.

### """ + "porque" (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Como "Clowns Laughing At You" porque todo es por diversión.
  - La llamo "A a la Z" porque todo empezó y terminó con ella.
  - No se escribe "desgraciado" porque sí.

### """ + "quiere" (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Argi Beltz" quiere decir "luz negra".
  - "Basajaun" quiere decir "el señor del bosque" en euskera.
  - ¿"Tumor" quiere decir lo mismo que "cáncer"?

### """ + "qué" (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Y estos "analfabetos" qué van a saber de ley, hombre.
  - ¿"Sí" qué?
  - ¿La "J" qué significa?

### """ + "será" (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Con "sí" será suficiente.
  - La gente va a tomar la Zona Oeste entera, el Barrio "Tanque" será nuestro.
  - ¿Crees que el Piamontés a quien apodan "El Caballero" será mejor?

### """ + "te" (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Homosexual" te sale muy mal.
  - ¿"La banda del Mercedes" te dice algo?
  - ¿Crees que ser "genial y divertido" te da permiso para hacer cualquier cosa?

### """ + "tienen" (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Corazón" y "Coro" tienen la misma pronunciación.
  - Las "Dagas Voladoras" tienen muchos jefes.
  - Los "mondoshawan" tienen en su posesión el única arma para vencer el mal.

### "'" + "es" (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Creo que 'él' es más bien 'ella'.
  - El 'soldado' es un cargo de más responsabilidad.
  - Más importante que 'qué' es 'cuándo' .

### "--" + "No" (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Es que-- No lo sé.
  - Eso va a ser-- No.
  - Molesto -- No.

### "Al" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Al "Grand Hotel".
  - ¿Al "pantión"?
  - ¿Al "teaaatro"?

### "Babino" + "t" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Babinot, date prisa, ¿quieres?
  - Babinot, se acabaron las vacaciones.
  - Babinot, ¿qué haces?

### "Berta" + "—" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —El dinero todavía está en el hotel —le digo a Berta—.
  - —No lo creo —dice Berta—.
  - —Yo no vi nada —dice Berta—.

### "Beto" + "—" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —De acuerdo —me dice Beto—.
  - —Es mucho dinero —me dice Beto—.
  - —La señora quería estar con nosotros —me dice Beto—.

### "Como" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Como "Clowns Laughing At You" porque todo es por diversión.
  - Como "Gracias por haber nacido".
  - Como "We Are The World".

### "Damián" + "—" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Es para mi hijo —dijo Damián—.
  - —Gracias —dijo Damián—.
  - —Yo también tengo un hijo —dijo Damián—.

### "Elena" + "»" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Entonces escribo en la mano: «Ella es Elena».
  - Esto lo escribiste ayer, para mí: «Gracias por todo, Elena».
  - Pero en la mano tengo esto: «Ella es Elena».

### "Era" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Era "El tercer hombre."
  - Era "Los Tres Reyes Magos".
  - Era "Mont" algo.

### "Gabi" + "—" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Lalo está feliz —me dice Gabi—.
  - —Porque tiene miedo —dice Gabi—.
  - —¡Muy bien! —dice Gabi—.

### "Henrison" + "—" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Les pregunté a los de guardia —dijo Henrison—.
  - Mandé a los de apoyo de la pasarela —interrumpió Henrison—.
  - Sí, señora —contestó Henrison—.

### "Hombre" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Adelante, Hombre "D".
  - Hombre "D", su hombre.
  - Sabrán todo lo que hay que saber sobre el Hombre "D".

### "Irene" + "—" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Es porque con él nadie tiene miedo —dijo Irene—.
  - —¡Claro que sí! —dijo Irene—.
  - —¡Pero es un buen profesor! —dijo Irene—.

### "Joaquín" + "»" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Aquí dice «Joaquín».
  - Aquí dice: «Joaquín».
  - Y dice «Joaquín», porque yo soy Joaquín.

### "Las" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Las "Dagas Voladoras" siempre se mueven.
  - Las "Dagas Voladoras" tienen muchos jefes.
  - Las "geishas" de hoy en día son increíbles.

### "Lo" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Lo "cosieron" a balazos, Fraga.
  - Lo "lavaron".
  - ¿Lo "googleaste"?

### "Lola" + "—" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Bueno —dice Lola—.
  - —No, no —dice Lola—.
  - —Yo sé mucho de agua —dice Lola—, pero no es mi trabajo.

### "Los" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Los "Ottos" no tendrán tiempo para conocer Marsella.
  - Los "amigos de la infancia" me dan miedo.
  - Los "mondoshawan" tienen en su posesión el única arma para vencer el mal.

### "Marta" + "»" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Mira a Marta».
  - Pero todos los días, antes de trabajar, escribo: «Hola, Marta».
  - «Lo siento, Marta», escribo.

### "Piérde" + "te" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Piérdete, Dursley, bobo majadero.
  - Piérdete, ¿sí?
  - Piérdete.

### "Simón" + ":" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - En la cocina hay una nota de Simón: «No hay pan».
  - Mi nota está en la mesa, delante de Simón: «La luz no funciona».
  - Otra nota de Simón: «¿Desde cuándo?».

### "Spencerport" + "»" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Algo como «El Sol de Spencerport» o «El Sol y las Estrellas de Spencerport».
  - Algo como «El Sol de Spencerport» o «El Sol y las Estrellas de Spencerport».
  - «Spencerport» no aparecía en la lista.

### "algo" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Claro, pero no harán nada hasta que no ocurra algo "dramático".
  - Espero que tenga algo "bueno".
  - No existe algo "diferente".

### "años" + "»" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Gracias por estos diez años».
  - «Escribo sobre lo mismo desde hace diez años», le digo.
  - «Vivo en tus libros desde hace diez años», escribe, «y siempre hago lo que tú escribes.

### "carta" + ":" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Hoy, en el examen de Irene, encontré una carta:
  - Pero a veces piensa en su padre, y le ha escrito una carta: «Papá, si me quieres escuchar, puedes venir a cenar».
  - Una hora después, puedo leer la carta:

### "casa" + "»" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Vete de mi casa».
  - «Marta entra en la casa», escribo yo.
  - «Marta sale corriendo de la casa», escribo.

### "comer" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Dándonos de comer "eccema roti".
  - Quiero comer "takoyaki".
  - ¿Debo comer "eso" también?

### "contesté" + "—" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - A la mayoría de estas ideas jamás se me habrían ocurrido —contesté—.
  - Es todo lo que tengo —contesté—.
  - Siempre podemos cambiar la fecha de una reunión en particular —contesté—.

### "después" + "—" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Es muy buena —me dice después—.
  - —Irene —le dije después—, necesito ayuda otra vez.
  - —Ya no puedo cantar en la ciudad —me dice un día después—.

### "digo" + ":" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Le digo: 'quieto' y el dragón se queda quieto.
  - Por la noche, en la cama, le digo:
  - Siempre le digo: «Carmen no está».

### "dije" + ":" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Le dije: «Si te vas, ya no eres mi hermana».
  - Le dije: «¿Quieres una cerveza?».
  - Yo no quería estar sola, y le dije: «Si te vas a la ciudad, ya no eres mi hermana».

### "dirá" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El Führer se dirigirá a usted y usted dirá "Heil, Führer".
  - Su esposa dirá "Estoy orgullosa que sea mi marido."
  - Su hijo dirá "Estoy orgulloso que sea mi padre."

### "dirán" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Al oír su nombre, dirán "presente" y abordarán.
  - De hoy en adelante, dirán "don Pedro", ¿eh?
  - ¿Por qué les dirán "Esenciales del jazz"?

### "dos" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Kapoor con dos "o's".
  - Se supone que es con dos "S".
  - ¿Bien, aquí están las dos "madres"?

### "días" + "»" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Dije «buenos días» todos los días, y nadie me dijo nada.
  - Todos los días dice «buenos días», y Julia le dice: «¡Buenos días, Dora!».
  - Un día le hice una pregunta a usted en francés, y usted me dijo: «Buenos días».

### "eres" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Estás diciendo que eres "Totoro", ¿verdad?
  - Te creí bajo y ruin, pero eres "pior" que eso.
  - ¿Acaso eres "entrega-rápida"?

### "escribiste" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Espera, escribiste "Morris" mal.
  - ¿Por qué escribiste "virga" en la pared de mi casa?
  - ¿Tú escribiste "Bienvenido"?

### "escribo" + ":" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Estoy sentado delante de la computadora, y escribo:
  - Pero escribo:
  - Pero todos los días, antes de trabajar, escribo: «Hola, Marta».

### "este" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Qué está haciendo aquí en la casa de este "raspatablas"?
  - ¿Cómo se llamaba el proyecto original antes de este "Nuevo Aquarius"?
  - ¿Quién es este "Papá"?

### "esto" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Y esto "Una selección de diez años. "
  - Yo soy el que perdí el dinero, ¡y usted llama a esto "justicia"!
  - ¿Crees que mamá y papá llamarían a esto "casa"?

### "esto" + ":" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Con la foto está esto:
  - En la carta sólo había esto: «Necesito mi dinero.
  - Pero en la mano tengo esto: «Ella es Elena».

### "estos" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Pero estos "gauchos" siguen protestando.
  - Todos estos "trabajos" existen para paralizar la conciencia humana.
  - Y estos "analfabetos" qué van a saber de ley, hombre.

### "final" + "—" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Es verdad, la clase es muy buena —me dijo el inspector al final—.
  - —Siento mucho lo de hace diez años —me dice al final—.
  - —¡Ya está! —dijo al final—.

### "frase" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Eh, ¿te dice algo la frase "Trafalgar nueve"?
  - Y oiremos la frase "venir de visita" en los próximos diez segundos.
  - ¿Alguna vez leíste la frase "habitación ocupada"?

### "gracias" + "»" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Es «gracias» en mandarín.
  - Yo sólo tengo que decir «gracias» en francés.
  - ¿Cómo se dice «gracias» en checo?

### "gusta" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cuando dijiste que te gusta "Fever Dog".
  - Me gusta "para ti".
  - Pero me gusta "oyir" que me platiques de ella.

### "hacer" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Hay que hacer "Trincheras".
  - La gente empezó a hacer "schit".
  - ¿Vamos a hacer "la cocina"?

### "hay" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No hay "nosotros".
  - No, no hay "N".
  - ¿No hay "v" en China?

### "hermano" + "—" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Es Elena —me dice mi hermano—.
  - —Es verdad —dice mi hermano—.
  - —Lo sé —dice mi hermano—.

### "hijita" + "»" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Dicen que no trabajaba bien cuando no había visto por la mañana a «la hijita».
  - El no le decía «Nené», sino «la hijita».
  - Lejos de la casa está el pobre papá, trabajando para «la hijita».

### "hola" + "'" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Con el 'hola' ya era tuya.
  - Luego se paró el motor y alguien dijo 'hola'.
  - Oye un tiro, y antes de eso, 'hola'.

### "libro" + "»" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Me guardé la frase «en ningún libro»; nunca la había oído antes.
  - Si quieres, yo puedo terminar el libro».
  - «¿Dónde está tu libro» «Encima de la mesa.»

### "llamarla" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Tal vez sea mejor llamarla "Doctora".
  - También podría llamarla "El ojo" o "La escafandra".
  - ¿Los demás tenemos que llamarla "jefa"?

### "llamen" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No le gusta que le llamen "Sr.", le pone furioso.
  - Odio que me llamen "cuatro ojos".
  - ¿Te gusta que te llamen "madre"?

### "mejor" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El mejor "calavera" que la gente tiene.
  - ¡Si no puede entender por qué es mejor "Jacquart" que "Eyáculo"!
  - ¿O es mejor "mamá"?

### "mi" + "'jito" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Como siempre mi'jito, como siempre.
  - Mira mi'jito.
  - Sí mi'jito.

### "motel" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Debe de ser el motel "Bates".
  - Florrie, el alguacil quiere llamar al motel "Bates".
  - Sí, pasó la noche del sábado pasado en el motel "Bates".

### "muy" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Es todo muy "serpentino".
  - Mira, este color es muy "vergas".
  - Puedes estar muy "glücklich".

### "no" + ":" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Pero hoy no: hoy tengo una cita con Javier.
  - Pero la tumba de mi madre no: la empresa ha llevado todas las tumbas a la montaña.
  - Por eso te dije que no: «Si te vas a la ciudad, ya no eres mi hermana».

### "pero" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Michael" es un nombre de hombre pero "Michelle" es un nombre de mujer.
  - Aquí tengo unas rebajadas, pero "Kolombias" bien chidotas.
  - Vino pero "no está aquí".

### "piérde" + "te" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Deja de reírte y piérdete.
  - No te metas en esto y piérdete.
  - Vamos, piérdete.

### "pregunta" + "—" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Mamá, ¿quién es este? —me pregunta—.
  - —¿Quién es este hombre? —me pregunta—.
  - —¿Y Berta? —me pregunta—.

### "puso" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Le puso "Mi pequeño pony".
  - Por "servido" puso "joder".
  - ¿Te puso "Lady"?

### "qué" + "'" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - La pregunta correcta no es 'qué', sino 'a quién'.
  - Más importante que 'qué' es 'cuándo' .
  - Pues no saben dónde van, ni por qué'.

### "radio" + "—" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —¡Ya estamos lejos de la isla! —dice Celia por la radio—.
  - —¡Ya veo la luz! —dice Celia por la radio—.
  - —¿Dónde están? —dice Celia por la radio—.

### "respondí" + "—" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - El ocio, después —respondí—.
  - Son cosas que se aprenden en la escuela —respondí—.
  - Tanto como tú —respondí—.

### "show" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El show "Qué Grosero, Viejo" ya no existe.
  - El show "¡Qué Grosero, Viejo!" confirmó todo lo que oí.
  - Pondré a Hitler en el show "¡Qué Grosero, Viejo!"

### "sobre" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Algo sobre "Darby".
  - Escribe un ensayo sobre "La amistad".
  - Haberla hecho sobre "Mickey Mouse".

### "te" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El que te "traiba" de puerquito en la escuela.
  - No te "interesa" lo que los demás crean.
  - ¿Cómo que te "libere"?

### "tipo" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Algo tipo "aloha".
  - ¡Y el tipo "cuidadoso" es como su esposa bien vestida!
  - Él es del tipo "haz lo que digo, no lo que hago".

### "todo" + ":" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Ahora Sofía lo sabe todo: al teléfono había un hombre, y era yo, mañana.
  - En el tren, Sofía ya lo sabe todo: el hombre, el coche y el accidente.
  - Papá habla de todo: de Teresa, del trabajo, de la vida.

### "tres" + ":" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Ahora estamos juntos los tres: Diego, Clara y yo.
  - En casa somos tres: mi padre, el perro y yo.
  - En nuestra banda somos tres: Lalo, Gabi y yo.

### "tus" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Conozco tus "segundos".
  - Yo llevaré a tus "niños" a casa.
  - ¡Y tus "shondesh" son famosos!

### "vez" + ":" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Mañana voy a decir otra vez: «¿Quién eres?».
  - Pero mañana voy a decir otra vez: «¿Quién eres?».
  - Todos los días te digo lo mismo, y todos los días es otra vez: «¿Quién eres?».

### "visto" + """ (3 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - He visto "La Guerra de las Galaxias" dos veces.
  - ¿Has visto "El planeta de los simios"?
  - ¿Qué puedo hacer, Sweetu, si no he visto "Dil Chahta Hai"?

### "—" + "Era" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Era para mis hijos —dice Óscar—.
  - —Era su cumpleaños —me dice Beto.
  - —Era un buen hombre —dice Amparo—.

### "—" + "Escucha" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Escucha —dice el hombre—.
  - —Escucha, por favor —me dice—.
  - —Escucha.

### "—" + "Esto" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Esto es para tu barco —dice—.
  - —Esto es para usted —dice.
  - —Esto no es sopa —dice—.

### "—" + "Felipe" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Felipe estaba en casa conmigo —me dice—.
  - —Felipe no fue —me dice—.
  - —Felipe también tiene una familia.

### "—" + "Mamá" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Mamá todavía está en la ciudad —me dice papá—.
  - —Mamá, ¿la nariz de papá es así?
  - —Mamá, ¿quién es este? —me pregunta—.

### "—" + "Se" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Se llama Iván —le dije—.
  - —Se lo dijo a su madre, y yo estaba en la puerta.
  - —Se va a casar con un hombre muy rico —dijo luego—.

### "—" + "Tenemos" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Tenemos que buscar en el granero —dice el capitán.
  - —Tenemos que sacar el agua —le dije—, o vamos a morir todos.
  - —Tenemos un problema —me dice—.

### "—" + "Tengo" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Tengo que decir la verdad —le dije—.
  - —Tengo que volver a casa ahora mismo —dice—.
  - —Tengo un mensaje de Lalo —me dice—.

### "—" + "Tu" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Tu madre y yo hicimos esta casa —dice—.
  - —Tu tía no me quería aquí —me dice un día—.
  - —Tu voto era muy importante —me dice mi padre una noche—.

### "—" + "preguntó" (3 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Aparte de cuchillos —preguntó.
  - Así nadie podrá quejarse, aunque seguro que lo intentarán —preguntó.
  - Tú andas por todas partes —preguntó William.

### """ + "No" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - " No, no tengo hambre."
  - Los enanos no "recuperan fuerzas" No le preste atención, joven hobbit.

### """ + "antes" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No, "aterrizamos" antes a la señora.
  - Sé que oí el nombre "Snakes" antes.

### """ + "así" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Y Piku, dijiste que querías un "viaje de aventura" así que esto lo es.
  - ¿Han escrito todos "cebolla" así?

### """ + "canta" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "¡Quiquiriquí!" canta el gallo por la mañana.
  - El grupo "Nautilos" canta.

### """ + "después" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Chile, la felicidad está llegando" y "hola" después.
  - Me encanta un poco de "poesía" después de la cena.

### """ + "dice" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Fumar mata" dice.
  - "¡Cinco!" dice Álex.

### """ + "digital" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Creo que es un "zoom" digital.
  - ¡Ha hecho un "zoom" digital!

### """ + "e" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Busqué en Google "terapia artística" e improvisé el resto.
  - ¿Qué pensaría la gente si de repente comenzamos a decir "Agda" e "Isak"?

### """ + "el" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Fue ese "por favor" el que recuerdo.
  - Yo no "busco" el papado.

### """ + "esta" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Che, ¿qué le pasa a la "A" esta máquina?
  - Vamos a darle un golpe al viejo "polvo de Talco" esta noche.

### """ + "gritó" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "¡Regresa!" gritó él.
  - "¡Ten cuidado con la trampa!" gritó ella.

### """ + "hace" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Qué "calorazo" hace.
  - Vi "La guerra de las galaxias" hace unos meses.

### """ + "hasta" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Nunca digas eres miembro de los "Cuerpos Heroicos" hasta morir.
  - Unas "Kolombias" del Perú y unas "Kolombias" hasta de Argentina.

### """ + "le" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "¡No me conduzcas a la tentación!" le dijo la rana a la mosca.
  - No sé si la palabra "auto" le hace justicia.

### """ + "los" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La "presión demográfica" los balancea.
  - Y un grupo de rufianes llamados "Los Payasos" los atacaron.

### """ + "mayúscula" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Con "M" mayúscula, y una enorme tilde para marcar bien el acento.
  - Se escribe Nudillos, con "N" mayúscula.

### """ + "mañana" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El "doctor" está sin el "estetoscopio" mañana.
  - Hay que rodar "la cocina" mañana.

### """ + "nada" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Bueno, en realidad no "dice" nada.
  - Yo no he "perdido" nada.

### """ + "ni" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Quiero" ni siquiera es la palabra correcta.
  - Ni un "carajo" ni un "mierda".

### """ + "nunca" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No seguimos mapas del tesoro y la "X" nunca marca el lugar.
  - ¿No va a haber una "Columna de Amor" nunca más?

### """ + "pistola" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Es "mi" pistola.
  - Ni hablar mujer "trais" pistola.

### """ + "respondió" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Solo estoy considerando mi deseo," respondió el conejito negro.
  - "Soy japonés" respondió el niño.

### """ + "si" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No habrá "lagaan" si ganamos.
  - No usaríamos la forma "vosotros" si no viviéramos en España.

### """ + "sin" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Dije "unidos" sin querer.
  - ¿Cómo hago una película llamada "El viejo molino" sin un molino?

### """ + "sobre" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cantará "Suspicious Minds" sobre mi cadáver.
  - Dice "micrófono" sobre el botón.

### """ + "sólo" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Nube inmensa" sólo es un mote que ayuda a sobrevivir.
  - Me pregunto por qué se pone esos "ajustadores" sólo para los nuevos huéspedes.

### """ + "tres" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Dijo que podría cancelar el "lagaan" tres años.
  - Isar "Kaka," tres meses es suficiente.

### """ + "tu" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Va a "pimpear" tu bici.
  - ¡Chachita, Chachita, unos changos están "vaciando" tu cantón!

### """ + "tú" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Aunque esta vez sea la última vez que nos "véamos" tú y yo.
  - ¿No te iba a ir para los "Unites" tú?

### """ + "un" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Qué mierda es esto" un carajo.
  - Existe una droga llamada "Timing" un supresor del sueño.

### """ + "ése" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Conservaremos el tiempo" ése es nuestro lema.
  - ¿ Qué le habrá visto tu mamá al "grifo" ése?

### "'" + "." (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Di: 'Ah' .
  - Más importante que 'qué' es 'cuándo' .

### "'" + "se" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Aunque eso de 'Dios mío' se lo hayas añadido.
  - Por si 'mirar' se vuelve 'comprar'.

### "-" + "No" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No-- No tienes que ayudarme.
  - Oye, es bueno verte-- No, estaba mirando una película fantástica en la TV.

### "-" + "Yo" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Nosotros-- Yo estaba en el bosque, tú en el auto.
  - Yo-- Yo te inyecto, y luego tú a mí.

### "-" + "«" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - «Oye, ¿hace mucho tiempo que viste a Tom?» - «Pues sí, ¿por qué?»
  - «¿Me amas?» - «Yo no sé.»

### "--" + "Vamos" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Vamos a-- Vamos a la azotea.
  - Vamos a-- Vamos a ver.

### "." + ""¿" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Aquí viene Tom". "¿Qué quiere ahora?"
  - "Tengo que ver a Tom". "¿Para qué?"

### "A" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - A "Smokey Pete's".
  - ¿A "La dama y el vagabundo"?

### "Agatha" + "—" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Es un buen hombre —dijo Agatha—.
  - Las fracturas de las piernas son limpias —anunció Agatha—.

### "Antonio" + "—" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Después me enteré de que tiene problemas para contratar gente —dijo Antonio—.
  - Pero conozco al hombre indicado —respondió Antonio—.

### "Barcos" + "»" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Puede llamarla «Señora de los Barcos».
  - «¿Señora de los Barcos»?

### "Canta" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Canta "Soñando con el mundo fuera del convento."
  - Canta "Tú no eres nadie sin mí".

### "Celia" + "—" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Lo siento mucho —le digo a Celia—.
  - —¡Y yo perdí el mío esta noche! —dice Celia—.

### "Cinco Familias" + "'" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Con los jefes de las 'Cinco Familias'.
  - Una de las 'Cinco Familias', quizá todas.

### "Conoces" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Conoces "La Macarena"?
  - ¿Conoces "Soolaimon"?

### "Cuál" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Cuál "amor"?
  - ¿Cuál "todo"?

### "De" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - De "laca".
  - ¿De "Deux Moulins"?

### "Desert" + "‑" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Muro climático de Desert‑Tundratown puerta de acceso, ¡rápido!
  - Muro climático de Desert‑Tundratown, puerta de acceso.

### "Dices" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Dices "pobre", pero hay muchos grados de pobreza.
  - Dices "señor" y yo me volteo y busco a mi papá.

### "Dietrich" + "—" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Las ventas de pescado están repuntando —anunció Dietrich—.
  - Tienes razón —dijo Dietrich—.

### "Dime" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Dime "heil", jovencito.
  - Dime "heil".

### "Esa" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Esa "cosa" es una niña.
  - ¡Esa "nada" que solo te limpia el culo!

### "Escribió" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Escribió "saludos" al final de la carta y luego firmó su nombre.
  - ¿Escribió "señor"?

### "Ese" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ese "buen tipo" hizo una gran cosa hoy.
  - Ese "usted" me hundió hasta el quinto círculo del infierno.

### "Family Feud" + "»" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Ah, «Family Feud».
  - Estoy viendo «Family Feud».

### "Felipe" + "—" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Gracias —me dice Felipe—.
  - —¡No es verdad! —dice Felipe—.

### "Haber" + "te" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Haberte levantado antes.
  - Haberte traído para que mires fue un error.

### "Hari" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No desesperes, Hari "Bhai."
  - No, Hari "Kaka."

### "Hotel" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El nuevo punto de reunión es el Hotel "Golden Shepherd".
  - Hotel "Golden Shepherd".

### "Jeff" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Jeff "Babey".
  - Vocalización de Jeff "Bebay".

### "Keith" + "—" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Después lo traerán de vuelta aquí —dijo Keith—.
  - Justo encima de las puertas de entrada —dijo Keith—.

### "Marcos" + "—" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¿Dinero por perder? —dice Marcos—.
  - —Usted es el mejor —me dice Marcos—.

### "Martín" + "—" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Diez votaron que sí y diez que no —dice Martín—.
  - —Entonces vamos a votar otra vez, ahora mismo —dice Martín—.

### "No" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No "verga, verga" todo cuando hables.
  - ¿No "vergas"?

### "Nuria" + "—" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —En la ciudad yo puedo tener un buen trabajo —dice Nuria—, y él puede ir a la escuela a pie.
  - —Porque no tengo dinero —dice Nuria—.

### "Por" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Por "servido" puso "joder".
  - ¿Por "verdadero trabajo" se refiere a qué, exactamente?

### "Prado" + ":" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Después, todo el mundo puede leer lo que dice la señora Prado: «Dos amigos tienen la mejor sopa de la ciudad».
  - Después, todo el mundo puede leer lo que dice la señora Prado: «La mejor sopa de la ciudad es la del chico de los platos».

### "Quieres" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Quieres "Las Mil y Una Noches"?
  - ¿Quieres "panqueques"?

### "Samuel" + "—" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —¡Pero mamá! —dice Samuel—.
  - —¡Yo quiero pastel ahora! —dice Samuel—.

### "Señora" + ":" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Señora: estoy bien, y ya puedo caminar.
  - «Señora: gracias por hablar con el capitán», escribe.

### "Somos" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Somos "banderas".
  - Somos "su escudo y su espada".

### "Sparhawk" + "—" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Estoy por contárselo a Brunel —dijo Sparhawk—.
  - No los vi —dijo Sparhawk—.

### "Sverige" + "»" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Suecia se llama «Sverige» en sueco.
  - «Sverige» se llama Suecia en español.

### "Sírve" + "te" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Sírvete un trozo de pastel.
  - Sírvete, no sé si te gustará.

### "Tienes" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Tienes "Burbujas"?
  - ¿Tienes "campanilla seca" allí?

### "Tiramisú" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Especial del día, Tiramisú "Norma".
  - Te venís acá, y hacés el Tiramisú "Nino".

### "Tom" + "?" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Cuántas naranjas se comió Tom ?
  - ¿Entiendes lo que te está diciendo Tom ?

### "Vi" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Vi "Apocalypse Now" en el cine.
  - Vi "La guerra de las galaxias" hace unos meses.

### "a" + "»" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Con cautela, toqué la letra «a».
  - Se oyó un clic apenas perceptible y apareció una «m» después de la «a».

### "adiós" + "'" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Creo que lo que se dice es 'adiós'.
  - Guárdalo en tu corazón y adiós'.

### "algunos" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No duermes lo suficiente, porque también haces algunos "trabajos" privados.
  - Él piensa que es un tipo duro porque tiene algunos "me gusta".

### "apodan" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Me apodan "La Sombra".
  - ¿Crees que el Piamontés a quien apodan "El Caballero" será mejor?

### "aquí" + "'" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Al fin llegó al 'hasta aquí'.
  - Él dice 'la encontré' y luego repite 'está aquí'.

### "aquí" + "»" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - En la ventana había un letrero: «Todo lo que usted perdió está aquí».
  - «Chris Markofferson no guardaba su dinero aquí».

### "así" + ":" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Para mí, está muy bien así: casi no hay platos.
  - Siempre es así: nadie vio nada, nadie sabe nada.

### "bien" + "»" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Voy a escribir otra nota: «Está bien».
  - «Está bien», escribe Marta.

### "canta" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Disfrutemos de Zhou Xuan, que canta "Floreciendo".
  - ¿Quién es la que canta "La Niebla"?

### "cantando" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Estamos cantando "Amado, ven aquí".
  - Pasaremos un mes cantando "mamá" por la galaxia, y el planeta será nuestro.

### "ciudad" + "»" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Después, todo el mundo puede leer lo que dice la señora Prado: «Dos amigos tienen la mejor sopa de la ciudad».
  - Después, todo el mundo puede leer lo que dice: «La sopa de Ramiro es la mejor de la ciudad».

### "clan" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Un guerrero, del clan "cabeza de jarro".
  - ¿El clan "cabeza de jarro"?

### "cosa" + """" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Qué cosa ""sí""?
  - ¿Qué cosa ""vea""?

### "decirme" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La escuché perfectamente decirme "mamá".
  - ¿No vas a decirme "heil"?

### "decían" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Le decían "La Mula".
  - ¿Por qué le decían "Descalzo"?

### "desde" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - De acuerdo, Maximus, retomemos desde "lo definimos".
  - Pero desde "Papa Don't Preach" ya no.

### "despacio" + ":" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Dolores me dijo, muy despacio:
  - Por la noche, Dolores vino a mi casa con un café y me dijo, muy despacio:

### "dicen" + ":" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Como dicen: 'En boca cerrada, corazón contento'.
  - Ya sabes lo que dicen: más vale tarde que nunca.

### "dices" + ":" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Siempre dices: 'haz lo mejor'.
  - Una mañana te despiertas y dices: 'Mundo, te conozco.

### "digan" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Llévenlo a prisión y luego digan "se ha ido".
  - Y no digan "muy triste".

### "director" + "—" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Está bien —me dijo el director—.
  - —¿Qué? —dijo el director—.

### "dirías" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Cómo dirías "año" en kurdo?
  - ¿Cómo dirías "corazón" en vasco?

### "doctor" + "—" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Está usted muy mal —me dice el doctor—.
  - —¿Ramón? —dice el doctor—.

### "dragón" + "—" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Hola —me dijo el dragón—.
  - —¿Dinero? —dijo el dragón—.

### "día" + "—" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Fue muy difícil —me dice un día—.
  - —Tu tía no me quería aquí —me dice un día—.

### "encontrar" + "te" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - No esperaba encontrarte en un lugar como éste.
  - ¡Vaya, no esperaba encontrarte aquí a estas horas de la noche!

### "entiendo" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Sí, entiendo "libres".
  - Sí, entiendo "pum".

### "escribir" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Tommy no puede ni escribir "Ranger".
  - ¿Cómo debería escribir "pájaro" en tibetano?

### "esos" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Fíjate en todos esos "camineros" borrachos.
  - Me pregunto por qué se pone esos "ajustadores" sólo para los nuevos huéspedes.

### "estas" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Llamo a estas "Indra Angus".
  - Pero, en todas estas "técnicas infalibles", ¿Dónde estuvo la culpa?

### "está" + "»" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Siempre le digo: «Carmen no está».
  - —Entonces, ¿por qué siempre es «Carmen no está»?

### "están" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Las orcas se están "orcanizando".
  - ¡Chachita, Chachita, unos changos están "vaciando" tu cantón!

### "forma" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La "f" que forma "familia", es la misma que hay en "fracaso".
  - No usaríamos la forma "vosotros" si no viviéramos en España.

### "fue" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Está aquí, no estoy seguro si fue "creado".
  - La primera fue "rayo".

### "gracias" + "'" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Creo que la palabra que buscas es 'gracias'.
  - Es mi manera de decir 'gracias'.

### "gran" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Su vida entera es una gran "situación".
  - ¡Trabaja, hijo de la gran "mutter"!

### "grande" + ":" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Ahora yo tenía un problema muy grande: no sé nadar.
  - Vi a Tomás entrar en una casa grande: la casa de Vargas.

### "grita" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Si estás en peligro, grita "¡SOCORRO!".
  - Si uno grita "Alto", se desploma o se desmaya, la pelea se acaba.

### "grites" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Es inútil que grites "auxilio".
  - No importa cuánto grites "¡auuuu!", no te vas a transformar en un lobo.

### "haciendo" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Me tiene los huevos llenos, se cree que está haciendo "El Santo de la Espada".
  - ¿Qué, haciendo "el gato plateado?"

### "hagas" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No me hagas "rir".
  - Ándale, no te hagas "chicle", y sacas un alma del purgatorio.

### "hola" + "»" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Nunca dice ni «hola», siempre con la cara bajada.
  - Sólo hablamos por teléfono, y ella siempre le dice «hola» a Dora.

### "literalmente" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Aardvark" viene del afrikáans, y significa literalmente "cerdo hormiguero".
  - Burkina Faso significa literalmente "la patria de los hombres íntegros".

### "llamados" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - O también llamados "conejillos de Indias".
  - Y un grupo de rufianes llamados "Los Payasos" los atacaron.

### "llamaron" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Los llamaron "autoasesinatos".
  - Siempre te llamaron "Jug".

### "llamábamos" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Antes lo llamábamos "plus".
  - La llamábamos "Lady E".

### "llamé" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Porque te llamé "Cabezahueca"?
  - ¿Yo los llamé "Ottos"?

### "m" + "»" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Luego toqué la «m».
  - Se oyó un clic apenas perceptible y apareció una «m» después de la «a».

### "mano" + ":" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Ahora tengo esto en la mano: «Dora, después de la cena».
  - Entonces escribo en la mano: «Ella es Elena».

### "matar" + "»" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Si no, te voy a matar».
  - «En tus libros nunca puedo dormir, y siempre hay alguien que me quiere matar».

### "me" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cuando yo pido una cosa no me "contrasdisgas".
  - Pero no se me "ancina".

### "menudo" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Hawái es llamada a menudo "la perla del Pacífico".
  - Los periódicos a menudo "adaptan" la verdad.

### "mi" + "'" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Gracias mi'jita ni me acordaba.
  - Perdóname mi'jito.

### "momento" + "—" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Eso lo hizo callar por un momento—.
  - Me quedé pensando un momento—.

### "muchos" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Así que, ¡yo merezco mucho de "aquellos" por muchos "estos" que he dado!
  - He conocido a muchos "Marty Mausers" a lo largo de los siglos.

### "mujer" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Eres una mujer "copada".
  - Ni hablar mujer "trais" pistola.

### "no" + "»" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - A veces digo «sí», aunque quiero decir «no».
  - «Puedo escribir que no», escribe Marta, «pero no quiero pelear contigo.

### "nombre" + ":" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - El hombre me dijo su nombre: Tomás.
  - Tiene algo de la policía, con su foto y su nombre: Ana.

### "nosotros" + ":" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Después nos vamos nosotros: Emil, el cerdo y yo.
  - Después, todo el mundo puede leer lo que dice de nosotros: «No vayas a comer allí.

### "nota" + ":" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Luego busca un papel y escribe otra nota: «¿Por qué?».
  - Voy a escribir otra nota: «Está bien».

### "perro" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Llamamos a nuestro perro "White".
  - ¿Mike llama a su perro "Pochi"?

### "playa" + "»" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Deja su trabajo y se va a vivir cerca de la playa».
  - Después, Marta se va a vivir a la playa».

### "poco" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La seguridad, el seguro, es un poco "cheesy" ¿no?
  - ¿Es un poco "suave"?

### "policía" + "—" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Falta el dinero de mi hotel —le digo a la policía—.
  - —No sé quién es Joaquín —dice el policía—.

### "pone" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - En éste pone "Boda de Peter y Juliet".
  - Y en éste pone "corral".

### "prometo" + "'" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Dije 'te lo prometo'.
  - Dijiste: 'Dime y luego te lo prometo'.

### "pronuncia" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Se escribe como "Mano Hablar" y se pronuncia "Shu-wa".
  - Se pronuncia "Strauss".

### "puse" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Le puse "Menú del día".
  - ¡Ya me puse "loco como una cabra"!

### "respondió" + "—" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Hacer una entera lleva una eternidad —respondió—.
  - No respondió—.

### "revista" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - A mí, la revista "Veja" me ha llegado sin el envoltorio de plástico.
  - Me gusta leer la revista "La Ondo de Esperanto".

### "rodar" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Hay que rodar "la cocina" mañana.
  - No podemos rodar "El viejo molino".

### "ruta" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ejecutaré una ruta "de gancho" en súper cámara lenta.
  - Tengo una ruta "sin pasaporte".

### "ríe" + "—" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Mira al cerdo, y por fin se ríe—.
  - —Amparo se ríe—.

### "se" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Llore hasta que se "desogue".
  - ¿Cómo que se "suponía"?

### "si" + "'" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Ese es un gran 'si'.
  - Yo no necesito oír ningún 'si'.

### "signifique" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Me importa un carajo lo que signifique "indiferencia".
  - Me importa una mierda lo que signifique "indiferencia".

### "simplemente" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Todos la llamaban "La India", simplemente "La India".
  - ¡Diga simplemente "hello"!

### "somos" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No somos "recién llegados".
  - Éramos "Warsaw" pero ahora somos "Joy Division".

### "sé" + ":" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Ahora lo sé: Carmen le dio mi número, y no el de ella.
  - Ahora lo sé: por eso está aquí.

### "sé" + "»" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Otra nota mía: «No lo sé».
  - «No lo sé», escribe Marta.

### "también" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Puedes decir también "Prost".
  - ¿No soy también "encantadora"?

### "tanto" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Sí, pero mientras tanto "vamos a acompañarlo , es más seguro ".
  - ¿Por qué repites tanto "Pepsi"?

### "tienen" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Buenas, ¿tienen "Las Alas" de "Nautilos"?
  - ¿En esas autopistas tienen "dhabas"?

### "tocando" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - A mi venida estaban tocando "The Night The Lights Went Out In Georgia".
  - Es Sonic Youth tocando "Superstar" de los Carpenters.

### "trabajo" + "»" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Cuando viene alguien sin agua, siempre es lo mismo: «No es mi trabajo».
  - Y otra vez es lo mismo: «No es mi trabajo».

### "triste" + "»" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Quiero saber cómo está Dora, y él me dice: «Hace la comida y abre la puerta, pero siempre está triste».
  - «Dice que la gente va a comprar más libros si el final es triste».

### "término" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El viejo se ha apoderado del término "democracia".
  - Prefiero el término "capitalista aventurero".

### "viejo" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Continúo esperando que mi viejo "yo" regrese.
  - Vamos a darle un golpe al viejo "polvo de Talco" esta noche.

### "viendo" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Fue viendo "Caffe Muller".
  - Y sigues viendo "El Quatch".

### "¡" + "¿" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El capitán Yen¡ ¿Capitán Yen?
  - Por qué¡ ¿Qué hacen?

### "»" + "-" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - «Oye, ¿hace mucho tiempo que viste a Tom?» - «Pues sí, ¿por qué?»
  - «¿Me amas?» - «Yo no sé.»

### "¿" + "Con" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Con el mismo martillo?
  - ¿ Con quién hablo?

### "¿" + "Oye" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Oye papá?
  - ¿ Oye, manita?

### "¿" + "Quiénes" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Quiénes eran?
  - ¿ Quiénes son esos tipos?

### "¿" + "Saben" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Saben cuánto dinero perderán en una huelga?
  - ¿ Saben tus amigas que eres una estirada?

### "¿" + "Un" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Un coche?
  - ¿ Un trato?

### "¿" + "Verdad" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Verdad que no oyes?
  - ¿ Verdad?

### "¿" + "Ya" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Ya patrón?
  - ¿ Ya trajeron mi madera?

### "¿" + "cómo" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Joe, ¿ cómo te encuentras?
  - Johnny, ¿ cómo estás?

### "¿" + "quieres" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Johnny, ¿ quieres dejarlo ya?
  - Tom, ¿ quieres cerrar las puertas para que podamos iniciar la asamblea?

### "¿" + "qué" (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Sr. Kovak, ¿ qué se le ofrece?
  - Y a ti, ¿ qué?

### "ópera" + """ (2 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Evolucionó a partir la antigua ópera "Historia de la Querida."
  - No conozco la ópera "El Rey de los Gangsters y su Puta".

### "‑" + "Tundratown" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Muro climático de Desert‑Tundratown puerta de acceso, ¡rápido!
  - Muro climático de Desert‑Tundratown, puerta de acceso.

### "—" + "Antes" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Antes del accidente, sí.
  - —Antes eran ladrones.

### "—" + "Ayudar" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Ayudar a Lola.
  - —Ayudar a Paco.

### "—" + "Buen" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Buen día, señora.
  - —Buen día.

### "—" + "Buenas" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Buenas noches —me dice Simón.
  - —Buenas noches, señora —dice el capitán—.

### "—" + "Busco" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Busco mi cartera —dice el hombre.
  - —Busco mi cartera —dice él—.

### "—" + "Con" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Con Javier, mamá.
  - —Con esto puedo pagar la casa —dice—.

### "—" + "Desde" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Desde el día de la boda.
  - —Desde hoy —dice Firulais—.

### "—" + "Después" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Después del trabajo, vamos al parque.
  - —Después, nada.

### "—" + "Dice" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Dice que no puede salir.
  - —Dice que ya lo sabe, y que por eso tiene miedo.

### "—" + "Diez" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Diez votaron que sí y diez que no —dice Martín—.
  - —Diez votaron que sí y diez que no —me dice—.

### "—" + "Dora" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Dora no quiere abrir la puerta —le digo a Emilio—.
  - —Dora, abre la puerta azul, por favor.

### "—" + "Eres" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Eres mi amigo —le digo—.
  - —Eres muy bueno con tu papá —me dice—.

### "—" + "Espera" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Espera —dice Simón.
  - —Espera —me dice Ricardo—.

### "—" + "Hace" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Hace diez años fue igual.
  - —Hace meses que no como tan bien —dice el capitán—.

### "—" + "Inés" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Inés quería vivir en la ciudad, y yo no quería estar sola —me dice—.
  - —Inés, te tengo que decir algo —me dice—.

### "—" + "Lalo" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Lalo está feliz —me dice Gabi—.
  - —Lalo ya no está en el baño.

### "—" + "Nada" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Nada —le dije.
  - —Nada.

### "—" + "Podemos" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Podemos sacar el agua todos juntos —dijo Gaspar—.
  - —Podemos vivir sin ese dinero, papá.

### "—" + "Ricardo" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Ricardo quiere pedir perdón —le digo—.
  - —Ricardo —digo—, ¿dónde está el dinero?

### "—" + "Señor" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Señor Ruiz, hoy no puedo ir al trabajo.
  - —Señor, tengo una cartera con mucho dinero.

### "—" + "Siempre" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Siempre es el trabajo —dice Sofía—.
  - —Siempre tienes que trabajar.

### "—" + "Sofía" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Sofía no puede ir en el coche —dice el hombre—.
  - —Sofía, es el hombre.

### "—" + "Son" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Son para la señora que está en tu casa.
  - —Son recuerdos —me dijo—.

### "—" + "Tal" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Tal vez no.
  - —Tal vez.

### "—" + "Tiene" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Tiene que venir a la clase.
  - —Tiene razón —dice Ricardo.

### "—" + "Tienes" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Tienes que hablar con él.
  - —Tienes razón —me dice—.

### "—" + "Voto" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Voto que no —digo.
  - —Voto que sí —digo.

### "—" + "Voy" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Voy a comprar leche para el café —le dije.
  - —Voy a decir toda la verdad —me dijo—.

### "—" + "continuó" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Así que nos llevará un tiempo desenredar la situación —continuó Brunel—.
  - No hubo peleas a puñetazos, al menos no en tu local —continuó Kevin.

### "—" + "explicó" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Ese es el problema —explicó la abuela con educación.
  - Eso suma por lo menos tres barcos —explicó—.

### "—" + "expliqué" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Si se corre la voz, podrían asesinar a alguien —expliqué.
  - Tienen la Sabiduría Estelar —expliqué—.

### "—" + "les" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Capitán está muy mal —les digo.
  - —¡Vámonos! —les dice a los soldados—.

### "—" + "nos" (2 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —¡Está muy buena! —nos dice—.
  - —¡Un minuto! —nos dice Gabi desde la puerta.

### """ + "--" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "¿De que color es tu ropa interior?" -- "No llevo ninguna."

### """ + "=" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "La gente" = integrantes de cualquier fuerza policial.

### """ + "Aceves" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Y me está marcando el "Generalísimo" Aceves, pues así está cabrón.

### """ + "Acuña" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Subtítulos por Matías "Rojo" Acuña.

### """ + "Asthana" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - J "punto" Asthana, me echó.

### """ + "Así" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Protestas en Gwangju" Así no me dejan trabajar.

### """ + "Carter" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Me iban a llamar "Brush" Carter.

### """ + "Coleman" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Es una victoria por decisión unánime para Mark "The Hammer" Coleman.

### """ + "Collignon" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿"Señor" Collignon?

### """ + "Dijo" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Podría mostrarme su licencia de conducir, ¿por favor?" Dijo el vendedor.

### """ + "Eddie" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡El único e incomparable Clifton "Fou Fou" Eddie en batería!

### """ + "El" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Pero este exige ser llamado" El Audaz."

### """ + "Expreso del Puente Franklin" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Expreso del Puente Franklin" Expreso del Puente Franklin, ¿eh?

### """ + "Gobind Singh" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Que el "Guru" Gobind Singh, nos bendiga!

### """ + "Howard W." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "El trabajo te hace libre" Howard W.

### """ + "Munna" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Te sientes avergonzado, "hermano" Munna?

### """ + "Primero" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Declaración" Primero, pon tu dedo.

### """ + "Qureshi" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡A diferencia de tu padre el sádico "Hitler" Qureshi!

### """ + "Real" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - O su sorbete de "Frambuesa" Real.

### """ + "Roldán" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Oye,¿tienes el teléfono de la "Gringa" Roldán?

### """ + "Si" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "PARK Dong-won" Si le pregunta al Sr. Park, tal vez lo conozca.

### """ + "Sookee" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Sabe lo que dijo la "pobre" Sookee acerca de usted?

### """ + "Verduzco" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - De Tato el "Cursi" Verduzco.

### """ + "Y" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "No se te vaya a ir, Sam Gamyl" Y no lo permitiré.

### """ + "acaba" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El ser "play" acaba en donde empieza la intolerancia.

### """ + "ahora" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ser llamado "Sr." ahora.

### """ + "alargándola" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Y cuando piensan dicen "accha" alargándola.

### """ + "algo" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Era "Mont" algo.

### """ + "allí" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Tienes "campanilla seca" allí?

### """ + "amarillo" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El "Escarabajo" amarillo.

### """ + "anuncio" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - LA MENTIRA "Sra. Yolita" anuncio.

### """ + "apañado" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Lo que siento es que no lo "haigan" apañado a él también.

### """ + "arruina" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Una "mujer con pelotas" arruina a cualquier caballero.

### """ + "atrás" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Debes dejar el nombre "Bolsón" atrás.

### """ + "bastante" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Quiero "orimear" bastante!

### """ + "bien" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Aquí tengo unas rebajadas, pero "Kolombias" bien chidotas.

### """ + "borrachos" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Fíjate en todos esos "camineros" borrachos.

### """ + "carece" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Pero "tú" carece de sentido ahora.

### """ + "cerrada" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Estaba" cerrada.

### """ + "cerró" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El taller de TV "Adolf Hennecke" cerró.

### """ + "confirmó" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El show "¡Qué Grosero, Viejo!" confirmó todo lo que oí.

### """ + "contra" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La NSA ha emitido una orden de "disparar a primera vista" contra ti.

### """ + "cuidando" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Rojos" cuidando hijos de "rojos".

### """ + "demasiadas" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Estoy diciendo "por supuesto" demasiadas veces, ¿verdad?

### """ + "deriva" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La palabra "gentil" deriva de la traducción al latín de la palabra hebrea "goy".

### """ + "desde" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Billy Zane" desde arriba, ¿sí?

### """ + "desinfla" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Decir "siempre" o "nunca" desinfla las afirmaciones.

### """ + "dinero" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Qué hay de "El" dinero?

### """ + "dos" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - He visto "La Guerra de las Galaxias" dos veces.

### """ + "empezó" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cuando ella dijo "te extrañé" empezó a llorar.

### """ + "entró" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - André, el "Che Guevara" entró sin chaleco.

### """ + "eran" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Para ella, "trabajo" y "familia" eran sinónimos.

### """ + "escribe" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ah, qué piola, con la "a" escribe cualquiera.

### """ + "escribes" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ves, junto a "Dirección" escribes la URL.

### """ + "escrito" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Es "Halloween" escrito al revés.

### """ + "esto" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Cómo podría ser "suerte" esto?

### """ + "están" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Y es por eso que ahora ocho "Payasos" están en el hospital.

### """ + "existen" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Todos estos "trabajos" existen para paralizar la conciencia humana.

### """ + "favorito" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Tu "tadka daal" favorito, "aloo ki sabzi" y "kheer".

### """ + "frecuentemente" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Los letreros donde dice "alta tensión" frecuentemente son amarillos.

### """ + "grande" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Fíjate en una señal que tenga un "uno" grande.

### """ + "ha" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿He oído mal, o la palabra "pienso" ha escapado de tus labios?

### """ + "hablás" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cuando decís "mi hijo" hablás de Enrique, ¿no?

### """ + "hay" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Perdone, ¿cuántas "m" hay en "mañana"?

### """ + "haz" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Babs, en vez de "Don't Rain On My Parade" haz "People Who Need People".

### """ + "hizo" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ese "buen tipo" hizo una gran cosa hoy.

### """ + "hubiera" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Con "papá" hubiera estado mejor.

### """ + "indica" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - En toki pona, la partícula "o" indica que se está usando un verbo como comando.

### """ + "ir" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No he dicho que "quisiéramos" ir a juicio.

### """ + "jamás" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "La última noche" jamás iba a funcionar.

### """ + "juegas" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Mafafo" juegas libre.

### """ + "llamando" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Ellos, ellos" llamando a la puerta.

### """ + "lógica" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Según "su" lógica, usted tiene la culpa, como hemos oído.

### """ + "mal" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Espera, escribiste "Morris" mal.

### """ + "manda" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Pensiones" manda un cheque y prestaciones.

### """ + "manejaba" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El "Jalón" manejaba un colectivo antes de venir acá.

### """ + "marca" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La "X" marca el lugar.

### """ + "mató" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El "comando rojo" mató a los principales cabecillas de ADA.

### """ + "metálico" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La próxima vez no estaremos haciendo un gigantesco "pato" metálico.

### """ + "mil" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Me oyó decir "Te amo" mil veces.

### """ + "montaña" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - En mi corazón, la montaña Homi es "mi" montaña.

### """ + "más" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Las chicas deberían "acercarse" más a los policías!

### """ + "nos" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Todo nuestro "progreso técnico" nos ha proporcionado con confort, un estándar.

### """ + "nosotras" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Semos" nosotras.

### """ + "nuevamente" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Estás proyectando "Tiburón" nuevamente?

### """ + "or" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Les quiero hablar del "Shuwa" or lenguaje de signos.

### """ + "otra" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Rob anda con esa sonrisa de "mucho dinero" otra vez.

### """ + "parezco" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Entonces, ¿de qué "tipo" parezco?

### """ + "pequeñito" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Un "heil" pequeñito.

### """ + "pregunta" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Memsahib" pregunta que qué sabes del juego.

### """ + "primero" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Come el sushi "inari" primero.

### """ + "privados" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No duermes lo suficiente, porque también haces algunos "trabajos" privados.

### """ + "prolongados" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Estos "almuerzos" prolongados le dan ardor de estómago a mi jefe.

### """ + "puso" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Por "servido" puso "joder".

### """ + "regrese" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Continúo esperando que mi viejo "yo" regrese.

### """ + "resulta" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Menéame" resulta querer decir "menéame".

### """ + "rima" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Escopeta" rima con "morisqueta".

### """ + "romántica" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Me lo figuraba, " romántica de porra".

### """ + "sabe" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Memsahib" sabe que es injusto.

### """ + "semi" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La base es un "Nada" semi-seco.

### """ + "separado" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Por qué "embaixo" se escribe junto y "em cima" separado?

### """ + "señora" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Probe" señora.

### """ + "siempre" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Las "Dagas Voladoras" siempre se mueven.

### """ + "significan" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Las palabras inglesas "inflammable" y "flammable" significan lo mismo.

### """ + "siguen" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Pero estos "gauchos" siguen protestando.

### """ + "sino" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Pero no es un "adiós" sino un "hasta mañana".

### """ + "solo" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No enviarían al "mejor ingeniero" solo para cambiar una bombilla.

### """ + "somos" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Los que leímos el "Haedong" somos listos, ¿no?

### """ + "soy" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Y ese "alguno" soy yo, claro.

### """ + "susurró" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Cállate," susurró él.

### """ + "sí" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Chunuc" sí lo conocemos.

### """ + "tan" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Mira nomás qué "mobilario" tan padre.

### """ + "tenía" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Joe "Descalzo" tenía un problema.

### """ + "tipo" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - En "EL" tipo.

### """ + "tus" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cuando diga "tres" tus manos quedarán inmóviles.

### """ + "unos" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Luego encontramos otra "chica peinada" unos meses más tarde.

### """ + "usó" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Durante el popurrí de "Guitar Man" usó jeans.

### """ + "van" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Ustedes" van a hacer.

### """ + "vive" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ahí es donde "Eso" vive.

### """ + "volador" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El "Sikh" volador.

### """ + "voltearán" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cuando diga "YA" voltearán y dispararán a Chicó.

### """ + "volverá" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "La Tierra de Cham" volverá la próxima semana a la misma hora.

### """ + "voy" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Kaka," voy a buscar a Bhuvan.

### """" + "habla" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿De qué ""ajá"" habla?

### ""Ga"" + "es" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La "Ga" es muda.

### ""Peligroso"" + "y" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Necesitas controlar a "Peligroso" y Chantal.

### ""Trib"" + "hoy" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Hey, hablan muy bien de ti en el "Trib" hoy, ¿eh?

### ""Volendam Quai"" + "en" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Te veo en el "Volendam Quai" en dos días.

### "'" + "a" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Pero sólo le llamaba su 'dama' a una.

### "'" + "de" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Muy 'hielo' de tu parte haber venido.

### "'" + "durante" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ahora sólo usa la palabra 'maricón' durante el sexo.

### "'" + "eligieron" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Porque muchos otros 'payasos' eligieron este lugar.

### "'" + "en" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Necesito una 'buena bola' en diez o quince minutos.

### "'" + "está" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La palabra 'Navidad' está mal escrita.

### "'" + "lo" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Fue lo de 'virgen' lo que llamó la atención.

### "'" + "los" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Los de 'Tráfico' los llaman 'Casa de Huéspedes'.

### "'" + "mis" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Puedo 'lamer' mis propias bolas, muchas gracias.

### "'" + "más" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Un 'bien' más y no le voy a creer.

### "'" + "o" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cómprate un 'filete de béisbol' o algo.

### "'" + "otra" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Vaya, 'La Voz de su Amo' otra vez.

### "'" + "que" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Todo el mundo acepta la 'verdad' que le decimos.

### "'" + "ya" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Con el 'hola' ya era tuya.

### "'Señor de los Anillos" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Tiene una mochila del 'Señor de los Anillos'.

### "+" + "Alt" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - También puedes usar el atajo de teclado Ctrl+Alt+R.

### "+" + "R" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - También puedes usar el atajo de teclado Ctrl+Alt+R.

### "," + "." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No ahora, .

### "," + "C." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Uno, C.

### "," + "Usted" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Mi Dios,Usted tiene el caso del Destripador.

### "," + "entendemos" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Sí,entendemos que ustedes eran amigas de ambas damas.

### "," + "me" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Justo lo que le interesa,me parece.

### "," + "vamos" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Está bien,vamos hombres, ya despejen el pasaje.

### "," + "¡" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Es un tanque este carro,¡eh!

### "," + "“" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Un título divertido, “Cualquiera puede cocinar”.

### ","" + "ni" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Burbujas," ni idea.

### ","" + "pues" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Spregel," pues spregel.

### "-" + ""¿" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Esta conversación nunca ocurrió." - "¿Qué conversación?"

### "-" + "Bueno" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Bueno pero quedate se-- Bueno, por eso, quedate sentado acá.

### "-" + "Ella" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ella-- Ella sigue diciendo mi nombre, pero no sé quién es.

### "-" + "Las" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Desde que-- Las cosas están mejor.

### "-" + "Lo" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No, tú- Lo siento, tienes razón.

### "-" + "Me" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Eres raro - Me gustas.

### "-" + "Nada" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Mi punto fuerte es mi filosofía - Nada arriesgado, nada ganado.

### "-" + "Nunca" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Te amo" - Nunca podría decir algo así.

### "-" + "Oye" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Sólo-- Oye, ve más despacio.

### "-" + "Te" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No te he visto-- Te ves espléndida.

### "-" + "Tú" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Tú-- Tú estás precisando anteojos.

### "-" + "a" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Vamos a salir - a menos que llueva.

### "-" + "cristiana" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Usted predica ciencia anti-blancos, anti- cristiana.

### "-" + "dos" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cielos-- dos años.

### "-" + "en" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Yo-yo-yo te estaba mirando en-- en Free-Vee!

### "-" + "estaba" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Yo abrí la caja - estaba vacía.

### "-" + "fe" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Él tenía algo que yo no tenía - fe.

### "-" + "gente" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No, ustedes ca- gente acuática, como los zorros, son mamíferos inferiores.

### "-" + "he" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Beber o no beber - he ahí el dilema.

### "-" + "pescar" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Tengo muchas aficiones - pescar y escalar, por ejemplo.

### "-" + "primavera" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Hay cuatro estaciones en un año - primavera, verano, otoño, e invierno.

### "-" + "quizás" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Estas vacaciones no están siendo divertidas - quizás deberíamos volver a casa.

### "-" + "se" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ser calvo tiene al menos una ventaja - se ahorra mucho en champú.

### "-" + "subordinado" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Puedes describir la relación supervisor - subordinado ideal?

### "-" + "y" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Sólo podemos resistir cierta presión - y después la nave será aplastada.

### "--" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "¿De que color es tu ropa interior?" -- "No llevo ninguna."

### "--" + "Acá" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - A los plebitos -- Acá, mírame.

### "--" + "Alto" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Donde-- Alto.

### "--" + "Cómo" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Cómo-- Cómo cambiamos su curso?

### "--" + "Dale" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Sólo-- Dale las gracias a tu hermano.

### "--" + "Dices" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Y-- Dices que lo sacaste de un casillero de propiedad escolar.

### "--" + "Diez" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Estuve en-- Diez para ti, cariño.

### "--" + "Dios" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ahí es-- Dios.

### "--" + "Es" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Sí, no quise-- Es así.

### "--" + "Escucha" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Tu bebé va a estar-- Escucha.

### "--" + "Frenesí" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Y eso nos lleva al presente-- Frenesí Para Ambos Sexos.

### "--" + "Gracias" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - De hecho, me puede dar-- Gracias.

### "--" + "Hace" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Tenemos-- Hace mucho tiempo que prometen agua directa.

### "--" + "Justo" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Sala de enlace-- Justo allí está la sala de enlace.

### "--" + "Me" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Debo-- Me meteré en problemas.

### "--" + "Porque" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Quieres que-- Porque podemos mostrarte el verdadero Berlín, si quieres.

### "--" + "Yo" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Yo-- Yo me voy.

### "--" + "a" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Quisiera ir de visita-- a Nueva Inglaterra.

### "--" + "el" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Todo esto con Henry-- el tipo que es el asistente del gobernador.

### "--" + "esa" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Sí, no, esa-- esa era mi siguiente opción.

### "--" + "eso" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ah, sí, eso fue-- eso fue hace mucho tiempo.

### "--" + "por" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Es sólo una muestra de agradecimiento-- por todo.

### "--" + "sí" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Me ayudarás-- sí, tú.

### "--" + "tú" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Hagamos una aventura juntos-- tú y yo finalmente.

### "--" + "vamos" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Oye, vamos-- vamos a hablar sobre esto.

### "--" + "yo" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Si quieres yo-- yo podría llevarlos.

### "--" + "Él" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No, yo-- Él estaba mirando la montaña.

### ".." + "ver" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Sí..ver que pasara con el cargo de locutor.

### "/" + "pelo" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Es húmedo y redondo, rodeado de pestañas/pelo.

### ":" + "no" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Repito:no entre al espacio aéreo del aeropuerto.

### "AMERICANAS" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - MARAVILLAS AMERICANAS "Oye, ser como los demás es ser tonto."

### "Academia" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Pasar por el bar» no es lo mismo que «ir directamente a la Academia».

### "Adiós" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Adiós "manguito".

### "Adrián" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Entonces mi madre me encontró y me dijo: «Ya estoy aquí, Adrián».

### "Agrega" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Agrega "Judío" aquí.

### "Ah" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Di: 'Ah' .

### "Ahh" + ".." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ahh ..

### "Alice" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Subrayé la palabra «Alice» para poner énfasis en ello.

### "Alinear" + "las" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Alinearlas, alinearlas con un poco de orden, que no suceda como la última vez.

### "Alka" + "–" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Alka–seltzer, ¿por qué?

### "Alt" + "+" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - También puedes usar el atajo de teclado Ctrl+Alt+R.

### "Amanda" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Buenas noches, Amanda», dijo Sparhawk.

### "Amanda Kirasdotr" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Mi madre, Kira —yo soy Amanda Kirasdotr—, murió hace más tiempo.

### "Amo" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Vaya, 'La Voz de su Amo' otra vez.

### "Ana" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Ana: el hombre de la foto es el espía.

### "Andrés" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Buenos días, Andrés», me dice.

### "Anoche" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Anoche "Apuéstate Algo" fue genial.

### "Antonio" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Casi dije «Antonio», y eso no era asunto suyo.

### "Aquí" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Aquí», dije en voz baja.

### "Artículos Valiosos" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Uno decía 'Vestuario' y el otro 'Artículos Valiosos'.

### "Asintió" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Asintió—.

### "Asqueroso" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Asqueroso—.

### "BARLOW" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ANDY BARLOW "Ken".

### "Bajo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Bajo "Nueva administración" de como quiera que se llamara ella.

### "Barfi" + ".." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Barfi ..

### "Barrio" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La gente va a tomar la Zona Oeste entera, el Barrio "Tanque" será nuestro.

### "Beberán" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Beberán "madeira"?

### "Blanco" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Basta de esta mierda de 'Sr. Blanco'.

### "Bonito" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Bonito "Hooky", muy bonito.

### "Borea" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Buscamos a tres hombres famosos —dijo Borea—.

### "Boston" + "." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - En octubre hará tres años que me mudé a Boston .

### "Boston" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Por qué necesito estar en Boston ?

### "Brunel" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Así que nos llevará un tiempo desenredar la situación —continuó Brunel—.

### "Bruno" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Mira a Clara, y luego mira a Bruno—.

### "Buscaré" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Buscaré "campanilla seca".

### "Buscaste" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Buscaste "Negro" en un diccionario?

### "Busquémos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Busquémos "Blanco".

### "Cada" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cada "Comando" estaba en un ala aislada.

### "Café" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Conoce la floristería al lado del Café "A l'Ami Pierrot"?

### "Cantando" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Cantando "Ven aquí, ven aquí" a Chaddaji?

### "Cantará" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cantará "Suspicious Minds" sobre mi cadáver.

### "Cantarás" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cantarás "Tiny Bubbles".

### "Cantaré" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cantaré "Eye of the Tiger" y cerraré con "Suspicious Minds".

### "Cantas" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Cantas "Play Me"?

### "Cantemos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Cantemos "Cumpleaños Feliz"!

### "Capital" + "¡" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¿A la Capital¡?

### "Casa de Huéspedes" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Los de 'Tráfico' los llaman 'Casa de Huéspedes'.

### "Chicó" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Pero le dije a Chicó "el padre se va enfadar".

### "Clifton" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡El único e incomparable Clifton "Fou Fou" Eddie en batería!

### "Club" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Samba en el Club "Arpege".

### "Cobardes" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cobardes "Y al verle, se arroja sobre él enloquecida de dolor."

### "Colonia" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Colonia "Shipr".

### "Comnet" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Comnet».

### "Compañía" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Las azafatas están formadas en la Compañía "Cinco Continebtes".

### "Ctrl" + "+" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - También puedes usar el atajo de teclado Ctrl+Alt+R.

### "DISPONIBILIDAD" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - REVISANDO DISPONIBILIDAD "Adolf punto Hitler" está tomado.

### "Da" + "me" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Dame cinco.

### "Decirle" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Decirle "sí" al futuro significaba decirle "adiós" a mi papá, para siempre.

### "Decía" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Decía "D-Fens".

### "Defina" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Defina "óptimas" en este caso.

### "Define" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Define "responsabilidad".

### "Demasiados" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Demasiados "diversos", Chris.

### "Denomínalo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Denomínalo "desasosiego por el aislamiento".

### "Desde" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Desde "Qué dulce concierto".

### "Deutschland" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Alemania se llama «Deutschland» en alemán.

### "Di" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Di: 'Ah' .

### "Di" + "me" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Dime, mamá.

### "Dice" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Dice: «Siento mucho lo de hace diez años, y también lo de anoche».

### "Dicen" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Dicen: 'No tienes que hacer esto'.

### "Diciendo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Diciendo "lo siento" ya está solucionado, ¿no?

### "Diga" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Diga "marido y mujer"!

### "Digamos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Digamos "su asesinato".

### "Digan" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Digan "Roseland"!

### "Digo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Digo "tú puedes", pero nunca te enseñé nada.

### "Dije" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Dije: 'Un día seré un policía del espacio verde'.

### "Dijiste" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Dijiste: 'Dime y luego te lo prometo'.

### "Diles" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Diles "adiós" a tus amigos.

### "Dios" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Solo hace referencia a 'la mano izquierda de Dios'.

### "Dirán" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Dirán "¡atrás lo amo, lo quiero en la cama!"

### "Dirás" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Dirás "El año pasado me acosté trece veces con ese señor y éste también"?

### "Disculpas" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Disculpas», decía la nota en mi buzón.

### "Dizque" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Dizque "usufructo".

### "Doble" + ""lagaan" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Doble "lagaan" para toda la provincia.

### "Dolores" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —¿Yo? —dijo Dolores—.

### "Dora" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Después le digo a Dora:

### "Dora" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Con la llave puedes salir sin Dora».

### "Dos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Dos "Menú Dorado".

### "Durga" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Y Durga "Bhabi"?

### "Dígale" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Dígale "Sr. Whitmore" o "señor".

### "Dígase" + "lo" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Dígaselo a sus colegas.

### "El" + ""Thumri" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El "Thumri", mi hija, y el "Dadra", mi hijo.

### "Elsa" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Hay otra cosa que podemos hacer —dice Elsa—.

### "Emil" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Emil».

### "Emil" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —La señora no sabía nada —dice Emil—.

### "Emilio" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Dora no quiere abrir la puerta —le digo a Emilio—.

### "Emporio Universal de la Honesta Amanda" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Iba a llamar a la tienda «El Emporio Universal de la Honesta Amanda».

### "Enseguida" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Enseguida», acepté.

### "Entonces" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Entonces "nada".

### "Erzsi" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Erzsi "la soprano".

### "Escribo" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Escribo: «Marta no entra en la casa vieja.

### "Escuchemos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Escuchemos "Huyendo por la noche".

### "Escuela" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Escuela "Santa María".

### "Estaba" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Estaba "tratando de huir"?

### "Estos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Estos "almuerzos" prolongados le dan ardor de estómago a mi jefe.

### "Estrellas" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Son de 'Barras y Estrellas'.

### "Está" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Está "paranclítica".

### "Eva" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —¿Por perder? —dice Eva—.

### "FINANCIERA" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - LIBERTAD FINANCIERA "MURIÓ POR NUESTROS PECADOS" ¿Cómo manejo?

### "Fuerzas de la Naturaleza" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Parece que no has visto 'Fuerzas de la Naturaleza'.

### "Gangman Style" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Gangman Style» es el video más visto en YouTube.

### "Gatitos" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Gatitos ?

### "Gobermno" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Gobermno».

### "Godoy" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Nada tiene que agradecerme, padre Godoy—le dijo el arzobispo.

### "Goli" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Goli "Chacha".

### "Google" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Busqué en Google "terapia artística" e improvisé el resto.

### "Gritando" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Gritando "¡Veneno!"

### "Gritemos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡¡Gritemos "vivan los novios", y tiremos arroz, ya está!!

### "Harborview House" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Está Harborview House», dije.

### "Hay" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Hay "harines" en este país?

### "Hey" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Hey "dispensario"!

### "Hitler" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Hitler "kaputt"!

### "Hoy" + ""asesiné" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Hoy "asesiné" una botella de cerveza.

### "Hércules" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Es un avión grande, entonces lo llamé 'el Hércules'.

### "IA" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Si la IA "piensa", o se aproxima al pensamiento, ¿quiénes somos?

### "IDIOMA" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - TRADUCTOR MAYA A NUESTRO IDIOMA "Invocar a los muertos."

### "Ikhwan khwan-m-Mukhbireen" + ".." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Tenemos que alimentar el Ikhwan khwan-m-Mukhbireen ..

### "Incluso" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Incluso "Los Payasos" se han escondido.

### "Iniciativa" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Vine a hablarle de 'Vengadores, la Iniciativa'.

### "Inés" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —No lo sé —dice Inés—.

### "Irá" + "n" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Irán le declaró la guerra a Estados Unidos.

### "Ishida" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Qué haces, Ishida ?

### "J" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - J "punto" Asthana, me echó.

### "Jesús" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - "Dijo Jesús—" "No me importa."

### "Jim" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Es un proyecto muy ambicioso —dijo Jim—.

### "K&K" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - El tipo de Spencerport —echó un vistazo al gallardete del K&K—.

### "Kat" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Esta vez solo tenemos una cuenta de depósitos —dijo Kat—.

### "La" + ""Ga"" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La "Ga" es muda.

### "Latvija" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Letonia se llama «Latvija» en letón.

### "Le" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Le "agarré la mano" a estar solo.

### "Lee" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Lee "El existencialismo es un humanismo".

### "Leviatha" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Era mi vecina, la abuela Leviatha—.

### "Leyó" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Leyó "Sputnik My Love" de Murakami en voz alta.

### "Li Yun" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Li Yun "Pantera voladora".

### "Llamarme" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Llamarme "ladrón", después él romper mi mercancía.

### "Llamémoslos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Llamémoslos "visitantes".

### "Lotacrix" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Lotacrix».

### "Luis" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Beatrice, dígame todo sobre los reinados a partir de Luis "el gordo".

### "MENTIRA" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - LA MENTIRA "Sra. Yolita" anuncio.

### "MUNDIAL" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - SUPREMACÍA MUNDIAL "Supremacía Mundial", y busca.

### "Marie" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «The Woodsboro, Marie».

### "Mark" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Es una victoria por decisión unánime para Mark "The Hammer" Coleman.

### "Matías" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Subtítulos por Matías "Rojo" Acuña.

### "Mañana" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Mañana» lo dijo con un gruñido fingido.

### "Mañana Feliz" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Buenos días niños, bienvenidos a otra «Mañana Feliz».

### "Memorium" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Queribus Memorium "Alto o te convertirás en una babosa".

### "Mi Da Biao" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Soy Mi Da Biao "Puño de Hierro".

### "Mira" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Mira: te gusta comer en la cama.

### "Mirás" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Mirás "Tom y Jerry"?

### "Molesto" + "--" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Molesto -- No.

### "Mucho" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Mucho "de acueldo".

### "Nacimiento" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Le he dado el nombre de Génesis, 'Nacimiento'.

### "Nando" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —El lunes es hoy —dijo Nando—.

### "Naoko" + "." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Naoko .

### "Nave" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Nave», corrigió Sparhawk.

### "Navidad" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - La palabra 'Navidad' está mal escrita.

### "Nené" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - El no le decía «Nené», sino «la hijita».

### "Nicholas" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Esa es una pregunta famosa —dijo Nicholas—.

### "Ningún" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ningún "Moonlight".

### "No" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¡No'ombre!

### "No" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «No», escribe ella.

### "O" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - O "Mela Ram y Mohan Dhaba".

### "O" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Kat formó una pequeña «O» con la boca.

### "Okonatta" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Okonatta» es la palabra correcta.

### "Orfanato" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Orfanato "Buen Pastor", dígame.

### "Otro" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Otro "autor"?

### "Padres" + "-" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Miembros del Grupo de Padres - ¿"Grupo de Padres?"

### "Papá" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Papá».

### "Para" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Para "reporter" ¿Qué más va a pasar?

### "Pavilion At The Shore" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Ha comido suficientes veces en el Pavilion At The Shore», añadí.

### "Pensé" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Pensé "Tendría que comprarle unos zapatos nuevos".

### "Pequeño Chino" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Un tipo al que llaman 'Pequeño Chino'.

### "Pilar" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Pilar: Estoy en el hospital.

### "Pilar" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Crees que nuestro padre me reconocerá, si también me convierto en un Pilar ?

### "Pinche" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Pinche "sudaca"!

### "Poded" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Poded "Patricia".

### "Pondré" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Pondré "deportes".

### "Profesor" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "El Profesor " ¿Qué es esto?

### "Prueba Instrumental" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Presento esto como la Prueba Instrumental "X".

### "Puedes" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Puedes "verlo" todo escuchando.

### "Puedo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Puedo "limpiar".

### "Puente" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Puente» es una exageración.

### "Quedas" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Quedas "institucionalizado".

### "Quiero" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Quiero "orimear" bastante!

### "Quiobas" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Quiobas "raza".

### "Quitaremos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Quitaremos "verdaderos" de esa frase?

### "Quién" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Quién "yo"?

### "Ramiro" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Todos los días, la gente le dice a Ramiro: «¡Gracias por la sopa!».

### "Ramón" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Voy a la casa y le digo a Ramón:

### "Randall" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Randall "El Escándalo".

### "Re" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Re'loco.

### "Repito" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Repito "diverso, diverso", bla, bla, bla, como un puto metrónomo.

### "Repito" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Repito:no entre al espacio aéreo del aeropuerto.

### "Resistir" + "se" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Resistirse es inútil.

### "Rita Pavone" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Por casualidad te acordás de un tema de Rita Pavone "Il Ballo del Mattone"?

### "Rosehip Way" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Drunken Jack’s estaba convenientemente ubicado junto a Rosehip Way—.

### "Rudolph" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - A Zenna —dijo Rudolph—.

### "Russell" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Russell "sahib" se enfadará.

### "Sarcasmo" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Sarcasmo ?

### "Seca" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Seca» es sinónimo de insegura.

### "Según" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Según "su" lógica, usted tiene la culpa, como hemos oído.

### "Señor" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Señor "Stross".

### "Señora" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Señora».

### "Shine" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Mandaste a una vieja a hacer tu chamba, Shine ?

### "Significan" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Significan "ayúdame a reavivar la luz".

### "Simone" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Vi la tumba de Jean-Paul Sartre y Simone "Bolívar".

### "Sin" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Sin "peros"!

### "Sobre" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Sobre "niños bien"?

### "Sol" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - La 'Tercera Roca desde el Sol', ahora lo entiendo.

### "Solemn" + "e" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Solemne.

### "Solo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Solo "Irene" de la primera parte.

### "Song Ming" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Soy Song Ming "Águila de hierro".

### "Sonreí" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Sonreí—.

### "Sonrisas" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Oye, 'Sonrisas'.

### "Soy" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Soy "Conciencia".

### "Sr." + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Pero no pienses que te voy a llamar 'Sr.'

### "Stanley Wilson" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Stanley Wilson "El Tenazas".

### "Steinheil" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Llamaron a la Sra. Steinheil "la gran mamona".

### "Su" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Su "ausweiss", hermana.

### "Séptimo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Séptimo "A".

### "Sí" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Sí "la milagrosa", regalo de mi madre.

### "TV" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El taller de TV "Adolf Hennecke" cerró.

### "Tanto" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Tanto "Borden, Borden", cuando todos sabemos que es Strauss.

### "Taperoá" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Esta noche, en la iglesia de Taperoá "La Pasión de Cristo"!

### "Tarta" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Tarta "banoffee"?

### "Tiene" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - A Dante lo conozco, pero a Alighieri-- ¿Tiene "h"?

### "Tienen" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Tienen "Las Alas", de "Nautilos"?

### "Tirador" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Vuelve a repartir, 'Tirador'.

### "Tocarán" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Tocarán "Holly Holy"?

### "Tom" + "." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Yo no sé qué está buscando Tom .

### "Tomás" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - La policía le dijo a Tomás: «Gracias por su ayuda.

### "Toque" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Toque "Mystification".

### "Toquen" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Toquen "Free Bird"!

### "Tratado" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Tratado».

### "Tráfico" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Los de 'Tráfico' los llaman 'Casa de Huéspedes'.

### "Tus" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Tus "Expedientes Secretos X".

### "Unas" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Unas "Kolombias" del Perú y unas "Kolombias" hasta de Argentina.

### "Unos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Unos "takeikos"!

### "Use" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Use "Cancillería Nuevo Reich".

### "Va" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Va "bien" con el verde.

### "Vamos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Vamos "caso especial".

### "Ve" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Ve "Durand"?

### "Vega" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Sin ese dinero, voy a matar a Vega».

### "Ven" + "." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ven .

### "Verdadero" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - De eso se trata 'Azul Verdadero'.

### "Ves" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Ves "Tom y Jerry"?

### "Vestuario" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Uno decía 'Vestuario' y el otro 'Artículos Valiosos'.

### "Vidal" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Vidal».

### "William Williamson" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Jacob era el hijo mayor de William Williamson—.

### "Ya" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Ya "lleganos"!

### "Yen" + "¡" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - El capitán Yen¡ ¿Capitán Yen?

### "Zoo" + "‑" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¡Zoo‑unidos!

### "a" + ""La-La Land" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Damas y caballeros, bienvenidos a "La-La Land".

### "a" + ""Peligroso"" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Necesitas controlar a "Peligroso" y Chantal.

### "a" + ""V" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - He traído la entrevista, copiada a "V".

### "a" + ""lechear" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Pero te pondrás enorme y tu pecho empezará a "lechear".

### "a" + ""¿Verdad o Mentira?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Muchas gracias y bienvenidos a "¿Verdad o Mentira?".

### "abierta" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - A unos cuantos se les quedó la boca abierta—.

### "abismo" + "-" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Llámalo un abismo - ¡Qué profundo que es!

### "abuela" + "." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Sólo escucharé a mi abuela .

### "accidente" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Eso debe haber sido antes de su 'accidente'.

### "aclara" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Pero no aclara "tratamiento prolongado".

### "acompañarlo" + "," (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Sí, pero mientras tanto "vamos a acompañarlo , es más seguro ".

### "actor" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Soy un actor "con empuje".

### "actores" + "," (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Somos actores , le traemos felicidad a la gente.

### "adecuada" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Está desocupada, salvo por la casa, pero me parece adecuada».

### "adelantar" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Podríamos adelantar "Kentucky Woman".

### "adentro" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Se movió un poco hacia adentro—.

### "aficiones" + "-" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Tengo muchas aficiones - pescar y escalar, por ejemplo.

### "agencia" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Nos mandan de la agencia "Urbis".

### "agua" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Todo el mundo se puso a sacar agua: Gaspar, los tres chicos, Iván y yo.

### "agua" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - La sopa es agua».

### "ahora" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Por qué, ahora "mi señor"?

### "ahí" + "." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Te arrepentirás si metes tus narices ahí .

### "ahí" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Todo el dinero todavía está ahí—.

### "alcanzar" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Corre más rápido que el hombre, y él no la puede alcanzar».

### "algo" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Anoche te quería decir algo: tengo novia.

### "alguien" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Quieres a alguien "disponible"?

### "allí" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Hace frío, pero está mejor allí».

### "alzarme" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Podrías alzarme ?

### "ambiente" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Dice que siempre digo "sí", y tú me educas en un ambiente "no".

### "americano" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Lo que dije fue: 'Dios existe y es americano'.

### "amiga" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Dice que soy la amiga "solitaria".

### "amigo" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Llevaba a Keith conmigo como mi «buen amigo».

### "amigos" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Mi hermano me dijo: «Hoy voy a estar contigo, con dos amigos».

### "amo" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Hay quien dice 'te amo' y no significa nada.

### "amor" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - La palabra que usé fue 'amor'.

### "ancianos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La dirección de la residencia para ancianos "La Paz".

### "anhelo" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Nunca olvidaré ese anhelo ?

### "anoche" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Dice: «Siento mucho lo de hace diez años, y también lo de anoche».

### "antemano" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Ya lo habíamos hablado de antemano—.

### "antigüedades" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Estudio fotográfico y tienda de antigüedades "Rong Seng".

### "anuncié" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Me gustaría conocerla —anuncié—.

### "anunció" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Esta vez no te vas a escapar —anunció—.

### "apago" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Dónde le apago ?

### "apertura" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Completó sin demora el rito de apertura—.

### "apodada" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Oye, ¿conoces a una tal Dorotea, apodada "la Cuarraca"?

### "apoyar" + "te" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - No te preocupes, estaré ahí para apoyarte pase lo que pase en la audiencia.

### "aprendizaje" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - También tenía tres hijos, todos necesitados de empleo o de un aprendizaje—.

### "apropiado" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿No sería más apropiado "La consagración de la primavera"?

### "aquí" + "." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Sólo estoy diciendo , podríamos construir una vida juntos aquí .

### "arancel" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Las ideas de «senado» y «arancel» eran nuevas para mí.

### "arma" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Dentro hay un hombre con un arma».

### "arrebatado" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Qué crueldad que el tiempo me la haya arrebatado ?

### "arriba" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Mano derecha sobre la escoba y digan: 'arriba'.

### "arriba" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Le hice una señal con el pulgar hacia arriba—.

### "artificial" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Zamenhof, el creador de la lengua artificial "esperanto", era un oftalmólogo.

### "artículo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Georg Dreyman escribió el artículo "Uno que se fue al otro lado".

### "asentí" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Al final asentí—.

### "aspecto" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Me gustaría ver al aspecto "con maquillaje".

### "asunto" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - En realidad, puso varios adjetivos delante de «asunto».

### "atención" + "." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Trastorno por déficit de la atención .

### "atrapen" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Me aseguraré de que los atrapen "in fraganti".

### "auténtica" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Fue una auténtica "lluvia industrial".

### "avergonzados" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Se miraron de un lado a otro, avergonzados—.

### "aviación" + "-" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Bueno, cuando hablamos de aplicar la última tecnología en aviación - ¡Mira aquí!

### "avisarme" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Gracias por venir a caballo a avisarme».

### "avisaré" + "." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Mañana te avisaré .

### "año" + "-" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Hay cuatro estaciones en un año - primavera, verano, otoño, e invierno.

### "bajando" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Siguen bajando», dijo.

### "bajito" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Yo te diré bajito "Ts-s-s" y te callarás.

### "bajo" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Después de la canción, Gabi me dice algo muy bajo:

### "banda" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Esta es la banda "del Mercedes".

### "bar" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El dueño del bar "Mala Yunta" ¿Puede ser?

### "bar" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Pasar por el bar» no es lo mismo que «ir directamente a la Academia».

### "barco" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Y será cierto que viaja en el barco "Mijail Svetlov?"

### "barco" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Es la capitana de mi barco».

### "barco" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Era la primera vez que me elogiaba de verdad por llevar mi propio barco—.

### "beber" + """" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El doctor se niega a beber ""a la salud"".

### "beber" + "-" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Beber o no beber - he ahí el dilema.

### "beso" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —¡Puedo pagar la casa! —dice, y me da un beso—.

### "bestia" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Hubo un pez que era 'la bestia'.

### "bien" + ""¿" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Más bien "¿A quién le hizo qué?"

### "bien" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Un 'bien' más y no le voy a creer.

### "blancos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Esta petición es cosa de esos malditos blancos "sahibs".

### "blancos" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Pero tienen un gran letrero que dice 'Solo blancos'.

### "boda" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Tal vez me va a decir: «Entonces no hay boda».

### "bola" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Necesito una 'buena bola' en diez o quince minutos.

### "bolsillo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - En mi bolsillo "Vete a la mierda".

### "borracho" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El cura llamó al borracho "esclavo del pecado".

### "bote" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Se quedó mirando nuestro bote—.

### "buenas" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Parece que las tuyas no fueron tan buenas», contesté.

### "bueno" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Pero no tiene otra casa, y su café es muy bueno».

### "busca" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Estar en un cartel de 'se busca'.

### "béisbol" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Cómprate un 'filete de béisbol' o algo.

### "búsqueda" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El motor de búsqueda "Yandex" también empezó a admitir la lengua tártara.

### "cabeza" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Negué con la cabeza—.

### "cafetera" + "." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Este coche es una cafetera .

### "café" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Sí, cantamos 'Eres la crema en mi café'.

### "café" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Esta tarde voy a estar en el café».

### "caja" + "-" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Yo abrí la caja - estaba vacía.

### "calidad" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Pescado de calidad para gente de calidad» era su lema.

### "calificativo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Utiliza el cauto calificativo "Creo".

### "cambiado" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Salvo que hemos cambiado "amor" por "Navidad".

### "camino" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —¡Señora! —dice alguien desde el camino—.

### "cantarías" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Creí que harías de Don Ho y cantarías "Tiny Bubbles".

### "cante" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Que cante "Crazy" o una de Lynyrd Skynyrd.

### "canten" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Todos los hijos de Dios canten "Aleluya"!

### "canto" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Siempre canto "One Way or Another".

### "cantó" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - John cantó "Imagine" en el escenario.

### "capitana" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Lo más rápido posible, capitana».

### "capitán" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Señora: gracias por hablar con el capitán», escribe.

### "cargado" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Casi siempre, lo que había dentro decía «no cargado».

### "casa" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Y esta noche todos están en casa: Alicia, Samuel y mi papá.

### "cena" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Ahora tengo esto en la mano: «Dora, después de la cena».

### "cenar" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Pero a veces piensa en su padre, y le ha escrito una carta: «Papá, si me quieres escuchar, puedes venir a cenar».

### "cerca" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Esa pregunta me tocaba demasiado de cerca—.

### "cherry" + "-" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Fui el otro día, ellos tienen unos tomates cherry - ¿Los Sargentos Jones?

### "chica" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Me pegas porque me odias» «No, te pego porque te quiero -respondió la chica».

### "cibercafé" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Lee Ji-goo volvó al cibercafé "Oppa".

### "cigarrillos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Buscaba cigarrillos "Sever" y cabellos rizados echados atrás a la moda.

### "ciudades" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - El «ir a pie a las ciudades» tomó mucho más tiempo de lo que habría imaginado.

### "clásico" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Es un clásico "contra las cuerdas".

### "coche" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Un minuto después, los tres estamos en el coche: Diego, Bruno y yo.

### "codicioso" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - En sus ojos apareció un brillo codicioso—.

### "cohete" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Déjame ver tu 'cohete'.

### "comenté" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Desde luego, matamos a bastantes —comenté—.

### "competencia" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Al final, otro letrero decía «y la competencia», con más tiras debajo.

### "comprar" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Por si 'mirar' se vuelve 'comprar'.

### "con" + ""Soolaimon" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Especialmente porque abriremos con "Soolaimon".

### "concurso" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ingresa en nuestro concurso "reconozco la cara".

### "conmigo" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Anoche, durante la tormenta, sólo había tres personas conmigo: Berta, que trabaja en la cocina, y dos hombres de la ciudad, Vidal y Germán.

### "conoce" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Nadie conoce "Soolaimon".

### "conocen" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Sólo conocen "Sweet Caroline".

### "consumiste" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Cuantas tazas de café consumiste ?

### "contar" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Casi siempre dice lo mismo: «Nada que contar».

### "contenido" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - No lo llames «contenido».

### "contento" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Como dicen: 'En boca cerrada, corazón contento'.

### "contestar" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No tiene que contestar "sí" o "no", conteste como le plazca.

### "contigo" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Pero hoy tengo miedo, y quiero hablar contigo».

### "contingencia" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Qué tal si llamamos al plan de contingencia "muerte solitaria"?

### "convencida" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Debí de parecer poco convencida—.

### "cooperativa" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Fundó la cooperativa "Taxi Ruso".

### "corazón" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Sus ojos resplandecientes aún brillan en mi corazón ?

### "coronavirus" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Trump llama al coronavirus "el virus chino".

### "corta" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - La regla es tomar la «ruta más corta».

### "cosa" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Habla muy rápido, y yo sólo entendí una cosa: «la fiesta».

### "cosas" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No tiene que pedirme las cosas "por favor".

### "cosas" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - No arreglo ese tipo de cosas'.

### "cosas" + ".." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No pospongas las cosas ..

### "crece" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Como dice el adagio, «aquello en lo que te enfocas crece».

### "crucero" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Bienvenidos al crucero "Bosque" del Yangtze.

### "cuadro" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El cuadro "Maino".

### "cuatro" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Creí haber oído 'los cuatro'.

### "cuatro" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - No tengo la menor idea de qué significa «nova capri corn es cuatro».

### "cuello" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Varios más le dieron la razón a voz en cuello—.

### "cumpleaños" + "." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Dentro de poco será mi cumpleaños .

### "curado" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Quizá ni siquiera sabía lo que me había hecho, más allá de «haberla curado».

### "curioso" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Ahora sonaba genuinamente curioso—.

### "cuándo" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Más importante que 'qué' es 'cuándo' .

### "cuántas" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Perdone, ¿cuántas "m" hay en "mañana"?

### "célebre" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Esta maldita perra, es la tristemente célebre "Bruja".

### "dale" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Por favor, dale "me gusta" a mi página de Facebook.

### "dama" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Pero sólo le llamaba su 'dama' a una.

### "de" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿En qué parte de ?

### "deberían" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Las chicas deberían "acercarse" más a los policías!

### "decir" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Tal vez me va a decir: «Entonces no hay boda».

### "decir" + "te" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Tengo que decirte algo, Mitch.

### "declararan" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Como si declararan "Hoy voy a tener relaciones sexuales".

### "decías" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Me pareció oír que me decías "Ace".

### "decís" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cuando decís "mi hijo" hablás de Enrique, ¿no?

### "defensa" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Quisiera presentarlas como evidencia de la defensa "Alpha" y "Bravo".

### "definirías" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Cómo definirías "felicidad"?

### "del" + ""Weser" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Es un placer tenerlo a bordo del "Weser", capitán.

### "del" + ""celebro" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No ves que están malas del "celebro".

### "delantera" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Guardo las velas en la parte delantera—.

### "deletrea" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Cómo se deletrea "bonita"?

### "demanda" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Tres días después, Suellen recibió el primer «aviso preliminar de demanda».

### "demás" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Como todo lo demás», respondí.

### "denominan" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ella es el tipo que los hombres denominan "impresionante".

### "desciende" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Martina dijo «desciende», y aquí estaba.

### "descomunal" + "." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El robo de las riquezas peruanas perpetrado por los españoles fue descomunal .

### "desconcierto" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Debí de poner cara de desconcierto—.

### "detective" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Es que eres detective», le digo.

### "di" + "la" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Si sabes la respuesta, levanta la mano y dila en voz alta.

### "dibujar" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Voy a dibujar "El Juicio Final".

### "dice" + ""¿" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Odio a la gente que dice "¿tengo razón?"

### "dicho" + ""¿" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Si hubiera venido después, hubieras dicho "¿Por qué tan tarde?"

### "diciendo" + "," (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Sólo estoy diciendo , podríamos construir una vida juntos aquí .

### "dientes" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Me reí entre dientes—.

### "diferente" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Quiero escribir algo diferente».

### "digamos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No, no digamos "su muerte".

### "digan" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Mano derecha sobre la escoba y digan: 'arriba'.

### "dijeran" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Es cierto que a ti, de niño, te apenaba que te dijeran "el Prieto"?

### "dijeron" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Pregunté qué era y me dijeron "Es Manderley".

### "dijimos" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Le dijimos: 'Así es la vida'.

### "dile" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Anda y dile "retardado".

### "dilé" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Solo dilé "Chicó".

### "dinero" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Entonces ve el dinero—.

### "dira" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Si estuviera molesta, te dira "no".

### "diremos" + ""¿" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Y responderemos y les diremos "¿Alguna vez hablaste con el Hermano Malcolm?"

### "diré" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ya no diré "sexy".

### "discurso" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Es como en el discurso "Yo tengo un sueño".

### "divertidas" + "-" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Estas vacaciones no están siendo divertidas - quizás deberíamos volver a casa.

### "diverting" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - King cat most diverting "King" significa Rey.

### "doble" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿No es injusto, el doble "lagaan"?

### "doble" + ""lagaan" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Es justicia exigir doble "lagaan"?

### "donde" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ahí es donde "Eso" vive.

### "dos" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Un poco del viejo 'uno-dos'.

### "dos" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - En casa siempre somos dos: mi hijo Hugo y yo.

### "doshes" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - La contraseña es «el gostak dimmea a los doshes».

### "día" + "." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cada día .

### "días" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Ahora es así todos los días: para mi abuela, yo siempre soy Inés.

### "dígale" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Pues dígale "Al País" que no.

### "dónde" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Hacia dónde "vas"?

### "e" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Qué pensaría la gente si de repente comenzamos a decir "Agda" e "Isak"?

### "el" + ""Caffe Muller" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Aquel que vi llorar en el "Caffe Muller".

### "el" + ""Día de la Resistencia India" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El Día de Colón debería ser recordado como el "Día de la Resistencia India".

### "el" + ""Kai-tu" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Es el Emperador quien debe quitar el "Kai-tu".

### "el" + ""Trib"" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Hey, hablan muy bien de ti en el "Trib" hoy, ¿eh?

### "el" + ""Volendam Quai"" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Te veo en el "Volendam Quai" en dos días.

### "el" + ""Witch Watch" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Claro que no, estoy haciendo el "Witch Watch".

### "el" + ""quite" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Tú, haz el "quite", no ves que es muy terca.

### "ella" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Creo que 'él' es más bien 'ella'.

### "ella" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Cuantos vasos de jugo se tomó ella ?

### "ella" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Puedes confiar en ella».

### "ellos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Hay algunos libros aquí, entre ellos "La vida de Petrarca".

### "emocionante" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Después de casi cinco años, ¿fue emocionante "a veces"?

### "enamorados" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Pero para una clienta especial como tú tengo 'enamorados'.

### "encontré" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Él dice 'la encontré' y luego repite 'está aquí'.

### "entenderlo" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Hasta me lo explicó de manera que yo pudiera entenderlo—.

### "entendido" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - De todo lo que has dicho sólo he entendido "sequedad".

### "entendés" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Qué sé yo, libres, ¿no entendés "libres"?

### "entiendo" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Para mí es difícil decir «no entiendo».

### "entre" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Parece que muchas personas no conocen la diferencia entre "flojo" y "perder".

### "era" + ""¿" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No era "¿Por qué Woo Jin me encerró?"

### "es" + ""copada" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La modernidad es "copada".

### "escaleras" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - En «La gente bajo las escaleras», ¿cómo llaman a la hija de Mamá y Papá?

### "escena" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Pensé que era uno de esos 'artistas de escena'.

### "escogió" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Hoy el maestro escogió "la cultura china" como tema.

### "escribe" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Después escribe: «Yo también sé escribir.

### "escribiera" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Que Rosario escribiera "Tarttalo" la conecta con el inductor de los otros casos.

### "escribir" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Quizá eso era «qué me enseñaron a escribir».

### "escribí" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Entonces, en la computadora, veo palabras que yo no escribí:

### "escrito" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ha escrito "Paranoia y magia", un tratado sobre este tema.

### "escritor" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Eres un escritor "in".

### "escuchando" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Y estás escuchando "La noche todavía es joven".

### "escuchar" + "lo" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Es un argumento fuerte que convence a cualquiera al escucharlo.

### "escucho" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ella dice "gracias", yo escucho "piérdete".

### "escuela" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Le dije al director de la escuela: «Sé hablar francés».

### "eso" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Pero un hombre está muerto, no llamaría a eso "el mal menor".

### "eso" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Es sólo eso: una historia.

### "eso" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Pero no tienes que matarme para eso».

### "espanto" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Por qué esas caras de espanto ?

### "español" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Cómo se dice en español "tu cara"?

### "esperó" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Y esperó—.

### "esposa" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Por qué llamó a su esposa "una perra"?

### "espía" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Ice «Listos para salir a la espía».

### "espía" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Pero el libro es de usted, ¿verdad? —dice el espía—.

### "esta" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - De otra forma, todo lo que nos queda es esta "verdad", "verdad".

### "estelar" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¿Hechos nuevos como «cómo construir una nave estelar»?

### "esto" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Dicen: 'No tienes que hacer esto'.

### "esto" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Sé que hace mucho que no hacemos esto».

### "estoy" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Afuera ya puedo ver dónde estoy: mi casa está por aquí.

### "estrenaron" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Si, fue cuando estrenaron "Anaconda".

### "existencias" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¿Cómo nos las arreglamos cuando «ya no quedaba nada en existencias»?

### "explicó" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Eso suma por lo menos tres barcos —explicó—.

### "expliqué" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Tienen la Sabiduría Estelar —expliqué—.

### "expresión" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Odio que los adultos empleen la expresión "sexualmente activa".

### "extrañas" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Ahora sí que navegaba por aguas muy extrañas—.

### "farfulló" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Confusa, la persona farfulló "Gracias".

### "farmacia" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La farmacia "Chikanuk".

### "favor" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Di 'por favor' y lo haré.

### "favor" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Escucha, por favor: Sofía no puede ir en el coche.

### "favor" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Esta vez no quiero hombres con armas, por favor».

### "favor" + "–" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¡Hoggbottom, no, por favor– Mi página.

### "fiesta" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Habla muy rápido, y yo sólo entendí una cosa: «la fiesta».

### "filosofía" + "-" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Mi punto fuerte es mi filosofía - Nada arriesgado, nada ganado.

### "firmar" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Lo podría firmar "para Phoebe"?

### "fluye" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿El agua del río fluye ?

### "fluyendo" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Sigue fluyendo ?

### "formas" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - De todas formas "la fecha de caducidad" era de hace dos meses.

### "foto" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Hoy, por fin, me llegó una carta con una foto: es Tomás con su hijo.

### "foto" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Te está buscando, y quiere la foto».

### "fotográfico" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Estudio fotográfico "Rong Sheng".

### "francés" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Usted sólo tiene que decir, en francés: «¿Quién quiere hablar?».

### "francés" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Le dije al director de la escuela: «Sé hablar francés».

### "frenos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Los frenos "Atala" y el manillar "D'Ambrosio."

### "frita" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - La señora Cook está siendo «frita» por el presidente, que quiere despedirla.

### "fue" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Lo que dije fue: 'Dios existe y es americano'.

### "fueron" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Entonces tal vez fueron "ángeles" ¿Le gusta más esa respuesta?

### "fumar" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No quiero fumar "Camels" ¡No!

### "funciona" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Mi nota está en la mesa, delante de Simón: «La luz no funciona».

### "funk" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Y qué, viejo, allá tienen funk "Proibidâo" también?

### "ganar" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Eso te hará ganar "Me gusta".

### "garabateada" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Me entregó una hoja escrita con su letra garabateada—.

### "gente" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿La gente "joven"?

### "gente" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Ha habido un hombre blanco en la historia que le haya ayudado a su gente ?

### "gente" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Soy el doctor —le dije a la gente—.

### "gigantesco" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La próxima vez no estaremos haciendo un gigantesco "pato" metálico.

### "gobierno" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Pero ¿qué significa «gobierno»?

### "grande" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Con un perro muy grande», escribo yo.

### "grita" + """" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Por qué grita ""hurra""?

### "gritan" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Por qué ustedes no gritan "qué se besen"?

### "gritar" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Heed volvió a gritar—.

### "griégos" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¿O había dicho «griégos»?

### "guardas" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Deben llamar a los guardas "Señor Carcelero".

### "haber" + "le" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Debería haberle dicho a Tom que no lo hiciera.

### "hablando" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Ella siguió hablando—.

### "hablar" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Ha hablado tanto alemán que se olvidó como hablar "brasileño"!

### "habrá" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No habrá "lagaan" si ganamos.

### "habér" + "telo" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¡Si te gustaba mi vestido, podías habértelo llevado, huevón!

### "había" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Si me había "amacizado" a dos chamacas pero a toditido tren.

### "hace" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La vaca hace "muuu" y el gato "miau".

### "hacen" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Los gatos hacen "miau, miau".

### "hacer" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Una sola persona decide qué voy a hacer: yo.

### "haces" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Todo lo haces "como siempre".

### "han" + ""cagao" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Si los vemos, la han "cagao".

### "hará" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Entonces, en lugar de él, el pariente hará "boom"!

### "hasta" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Voy a contar hasta "tres".

### "haz" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Babs, en vez de "Don't Rain On My Parade" haz "People Who Need People".

### "he" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Yo no he "perdido" nada.

### "hebrea" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La palabra "gentil" deriva de la traducción al latín de la palabra hebrea "goy".

### "hermano" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Luego le digo a mi hermano:

### "hermano" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Tengo aquí a un «hermano» perdido.

### "hicimos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Cómo cuando hicimos "Quatch"?

### "hielo" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Muy 'hielo' de tu parte haber venido.

### "hijo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Llamaron a su hijo "Tom".

### "hijo" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Puede ir con su hijo».

### "hijos" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Se fue muy lejos con sus hijos».

### "hipotéticos" + "." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Los lectores de ciencia ficción son adeptos a escenarios hipotéticos .

### "hit" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Aquí está la banda alemana Fex con su nuevo hit "Subways of Your Mind".

### "hizo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Por fin algo hizo "clic".

### "homosexuales" + ".." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Soy un gran modelo para los homosexuales ..

### "horrorosa" + ""F" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - O les pondré una gran y horrorosa "F".

### "hoyo" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Dios es fanático del 'tiro al hoyo'.

### "idea" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Victor entendió la idea—.

### "importante" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Sólo hay una cosa importante: nadie se lleva el barco sin hablar primero con el otro.

### "imprima" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - He dicho que imprima "estación".

### "impulso" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Esa es la de 'impulso' y esa también.

### "inglesas" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Las palabras inglesas "inflammable" y "flammable" significan lo mismo.

### "inglés" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Cómo se dice en inglés "marganets"?

### "inhibiciones" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Aun así, tuve que «vencer mis inhibiciones» para lanzarle un golpe fuerte.

### "inquietó" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Por un momento, algo me inquietó—.

### "inspector" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Una hora después, el director salió de la cocina y le dijo la verdad al inspector: él no sabe hablar francés, y yo tampoco.

### "insultando" + "¡" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¡Mira lo que me pasa, un loco que me está insultando¡¿Me quieres dejar?

### "intenciones" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Estabas diciendo algo de 'la mejor de las intenciones'.

### "intención" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Estabas diciendo algo sobre 'la mejor intención'.

### "interpretar" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Podemos interpretar "amiga" como gay.

### "inventar" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¿Qué significaba «inventar» el cero?

### "isla" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - No tenía ni idea de que estuviera pidiendo préstamos fuera de la isla—.

### "juicio" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Tu dijiste 'El día del juicio'.

### "juntos" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Desde hoy vamos a vivir juntos: tú, Bruno y yo.

### "juramento" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿E hicimos un solemne juramento ?

### "justicia" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Luchamos por la justicia ?

### "la" + ""Danza del Dios del Fuego"" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Es la primera vez que oigo de la "Danza del Dios del Fuego".

### "la" + ""Pensione Fiorini" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Quiero decir que estoy viviendo en la "Pensione Fiorini".

### "la" + "--" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ya no voy a comer niños de la -- ¡Bam!

### "labios" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Terry apretó los labios—.

### "lado" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Es la 'puerta a ningún lado'.

### "lado" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Un mes después llega una carta del otro lado:

### "lamer" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Puedo 'lamer' mis propias bolas, muchas gracias.

### "langosta" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¿Cómo se dice «langosta» en francés?

### "las" + ""Dagas Voladoras" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Fue un golpe duro para las "Dagas Voladoras".

### "latino" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "Occident" viene del verbo latino "occido", que significa "mato".

### "lee" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - En la cinta, Marlon Brando lee "The Hollow Man".

### "leer" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Deberías leer "La Vanguardia de Danzig".

### "lengua" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Soy bastante mayor que diez años, gracias, pero me mordí la lengua—.

### "leo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - A menudo leo "Veja", pero la semana pasada leí otra revista.

### "letra" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La letra "U".

### "letrero" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - En la ventana había un letrero: «Todo lo que usted perdió está aquí».

### "ley" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Bueno, estaba estirando un poco la ley—.

### "leyes" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - A esa lista la llamamos «leyes».

### "leí" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Fue cuando leí "El rebelde" de Terence Mann.

### "leído" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Has leído "Las manos sucias"?

### "leña" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «De ahí saco mi leña», dijo.

### "león" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Pero ustedes llaman a ese león "bien entrenado", no "bien educado".

### "león" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Tú eres la miel en el león'.

### "libro" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Leí el libro "La Divina Comedia".

### "licores" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Las provisiones especiales eran distintos licores—.

### "ligero" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Él empezó a caminar a paso ligero—.

### "lista" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Kat recitó una lista—.

### "llamabas" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Tú me llamabas "Baby".

### "llamando" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Me está llamando "mentiroso"?

### "llamarle" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Vamos a llamarle "tráfico ilegal portuario".

### "llamarse" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Tiene que llamarse "Brocheta de Pollo".

### "llamarte" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Solía llamarte "gitlee" cuando éramos niños.

### "llamará" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Se llamará "Mela Ram Dhaba".

### "llamarás" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Soy tu superior y me llamarás "señor".

### "llamaré" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - A partir de ahora, te llamaré "Gran Hermano".

### "llamaría" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Lo llamaría "mierda", pero eso insultaría a la mierda.

### "llamaríamos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Bueno, él no es lo que llamaríamos "normal".

### "llamaste" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Lo llamaste "El Cojo", creo.

### "llamándome" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Qué quieres decir llamándome "curioso"?

### "llegado" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Bertrand, no ha llegado "el gran decorado".

### "llevan" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No Majestad, los escoceses no llevan falda; llevan "kilts".

### "llevarme" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Puedes llevarme "Mami"?

### "llámale" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Y llámale "Soldado Santiago", no "Willy".

### "llámalo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Italianízalo, llámalo "pompono".

### "llámame" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Nadia, llámame "tío Mitia".

### "loca" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Me mordí la lengua en vez de añadir «esta gente está loca».

### "logrando" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Para mi sorpresa, lo estaba logrando—.

### "lorry" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - A un camión se lo llama «lorry» en Reino Unido.

### "luego" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Se va a casar con un hombre muy rico —dijo luego—.

### "luz" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Él ve nuestra sombra y dice: 'Hágase la luz'.

### "m" + "¡" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¡El m¡smo músico misero de la sitara!

### "madre" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Sigo llamando a mi madre "mamá".

### "maestro" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Pero recordarás a mi maestro "Grulla de Jiang Nan".

### "mal" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Un hermano para ti, para bien o para mal».

### "maldita" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Deja la maldita "Sociedad" en paz!

### "mamá" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Y al teléfono, mi mamá:

### "manicomios" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La gente siempre llama a los manicomios "algún lugar", ¿verdad?

### "manillar" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Los frenos "Atala" y el manillar "D'Ambrosio."

### "manos" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Logré esbozar una sonrisa no del todo inocente y retiré las manos—.

### "mantenemos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Acá nos mantenemos "grandes".

### "manzanas" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Aquí hay manzanas "Pepin shafran".

### "maravillosos" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Esos scones eran maravillosos—.

### "maricón" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Ahora sólo usa la palabra 'maricón' durante el sexo.

### "marido" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Luego habla con su marido:

### "mañana" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Siempre es «mañana».

### "mačka" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¿Cómo se dice «mačka» en español?

### "mejor" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Siempre dices: 'haz lo mejor'.

### "mejores" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Los nuestros habrían sido mejores—.

### "memorizaste" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Te memorizaste "Whiplash"?

### "mencione" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Por cierto, diga lo que diga, no mencione "Ronin de Hiroshima".

### "menos" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Por qué echo tanto de menos ?

### "mensaje" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Entonces Emilio me escribe un mensaje: «El jefe dice que la llave de la puerta azul está en la cocina.

### "mezcló" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La persona saludó a Bill, mientras éste mezcló "Qué tal" con "Cómo va".

### "mi" + ""Ausweiss" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Y ellos me renuevan mi "Ausweiss".

### "minutos" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Estaba segura de que ni de lejos necesitaría cinco minutos—.

### "mira" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Pero mira: por aquí está más largo que por allí.

### "mirar" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Por si 'mirar' se vuelve 'comprar'.

### "miro" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Siempre miro "La Habitación de Mima"!

### "misma" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - María se dijo a sí misma "soy muy afortunada".

### "mismo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Me llamo a mí mismo "John".

### "mitad" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Sus probabilidades de sobrevivir son de mitad y mitad'.

### "mitad" + "." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Así que de esta forma vive la otra mitad .

### "mojada" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Su corto cabello era como una brizna de hierba recién mojada ?

### "momento" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - A cada momento "tun, tun".

### "montaje" + "." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Los construyó sobre una línea de montaje .

### "morir" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - No quiero morir».

### "muchacho" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Llaman al muchacho "muchacho".

### "muchas" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Hay muchas "A" aquí.

### "mucho" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Me gustó mucho "Rebelde sin causa".

### "mucho" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Te quiero mucho».

### "muevas" + "¡" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - No te muevas¡ No te conviene.

### "mundo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Veo el mundo "sin dejar Beijing."

### "mundo" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Con todas las riquezas del mundo'.

### "mundo" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Luego lo sabe todo el mundo: él me dio dinero por perder.

### "mágica" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - La llamamos la teoría de 'la bala mágica'.

### "más" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Ya no te voy a ayudar más».

### "mástiles" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - La número dos es la que más se usa en los barcos de dos mástiles—.

### "médium" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Yo ya no trabajo de médium: ahora trabajo en la tienda de mi hermano.

### "mí" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Y aunque, por supuesto, eso no es importante para mí "Bueno, ¿por qué no?"

### "mía" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Otra nota mía: «No lo sé».

### "mío" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Aunque eso de 'Dios mío' se lo hayas añadido.

### "n" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Él era el rey del rock'n'roll.

### "nada" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ustedes no sienten nada "Es mi trabajo, no puedo evitarlo".

### "nada" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Lalo siempre me dice: «No le digas nada».

### "nada" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Había golpeado a Keith con toda la fuerza que tenía, y no había pasado nada—.

### "nadie" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Delante del juez, nadie "puede evitarlo"!

### "nativo" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - El examen es sobre 'El hijo nativo'.

### "necesariamente" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - "No mientas" no significa necesariamente "di la verdad".

### "necesitamos" + "–" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¡Carrots, necesitamos– ¡Nick!

### "necesito" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - No tengo el dinero de su padre, y tampoco lo necesito: todo el mundo quiere ver al campeón, así que todavía tengo trabajo.

### "negociadora" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - La mujer —su negociadora— lleva dos cuchillos enormes en el chaleco.

### "negro" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Luego echó fuego por la boca para cocinar, y todo quedó negro: la carne, el pan y la mesa.

### "ni" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Irrumpen en mi calle y no me dicen ni "hola".

### "ningún" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Aquí no hay ningún "muchacho".

### "niños" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Es inaceptable lo que sienten los niños "queer" por culpa de los reaccionarios.

### "no" + "‑" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Yo solo no‑ no entiendo.

### "no" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Un marinero podía tener las manos curtidas, pero desde luego el cirujano no—.

### "noche" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Tu voto era muy importante —me dice mi padre una noche—.

### "noches" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Di 'buenas noches' y vete a tu casa.

### "nocturno" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Era el guardia nocturno—.

### "normal" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Quiero una vida normal», escribe Marta.

### "nos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Ya nos "callanos"!

### "nos" + ""véamos" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Aunque esta vez sea la última vez que nos "véamos" tú y yo.

### "nosotros" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Amigo, esta vez no es 'nosotros'.

### "novela" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Quién escribió la novela "Askuti"?

### "novio" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Después de todo, la mitad creía que era mi novio—.

### "nuestra" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - O, si prefieres, puedes decir 'nuestra'.

### "nuestro" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Todo nuestro "progreso técnico" nos ha proporcionado con confort, un estándar.

### "nuevo" + ""Pabellón de las Peonías" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Haz escuchado sobre el nuevo "Pabellón de las Peonías"?

### "nuevo" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Cerca de casa encontré algo nuevo: la Tienda de los Recuerdos.

### "nuevo" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Antes hablaste de algo «nuevo».

### "nunca" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Nadie está nunca "bien" a nuestra edad.

### "o" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - La boca de Sparhawk formó una pequeña «o».

### "obra" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Ya nos conocemos todos, así que pongámonos manos a la obra».

### "observé" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Hay demasiadas disputas legales —observé—.

### "ocho" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Y es por eso que ahora ocho "Payasos" están en el hospital.

### "odiaron" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - En Internet odiaron "Forrest Gump".

### "odias" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Me pegas porque me odias» «No, te pego porque te quiero -respondió la chica».

### "oficio" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - No lo llames «oficio».

### "ofrecemos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Lo lamento, ya no ofrecemos "Servicios de Disculpas".

### "opción" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Por ejemplo, nos falta la opción "sólo con este grupo de palabras".

### "oportunidad" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - He oído bastantes quejas como para adivinar fácilmente cuál es su «oportunidad».

### "original" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Con el original "Lynxley Journal".

### "otra" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Luego encontramos otra "chica peinada" unos meses más tarde.

### "otra" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «En Bringobble había capas de gente que se escondía detrás de otra», dijo.

### "otra" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Él había estado reparándolos, pero no había relacionado una cosa con la otra—.

### "oír" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No le gusta oír "el fruto de tu vientre".

### "pa" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - A caballo vamos pa'l monte.

### "pacto" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El pacto "Si salgo vivo de esto".

### "padre" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - En el otro está tu padre: toda la vida de los dos juntos.

### "padre" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —¿Contigo? —dice mi padre—.

### "pagar" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Si no, no me va a pagar».

### "palabra" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Ahí estaba otra vez esa palabra—.

### "palomitas" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Ella dice: 'Sí, pero ésta se come mis palomitas'.

### "pan" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - En la cocina hay una nota de Simón: «No hay pan».

### "papel" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Y cuéntenos lo de «probados con papel».

### "papel" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - David estaba tomando notas en una hoja de papel—.

### "papá" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - La primera palabra de mi bebé fue «papá».

### "para" + ""K" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Eres demasiado importante para "K".

### "parece" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No parece "frágil".

### "parecía" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Usted dice que parecía "agotado".

### "partícula" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - En toki pona, la partícula "o" indica que se está usando un verbo como comando.

### "pausa" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Hizo una pausa—.

### "payasos" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Porque muchos otros 'payasos' eligieron este lugar.

### "pelo" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Era incluso peor que Keith para tomarme el pelo—.

### "pelota" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Es la pelota Marty Supreme, no la pelota "Marty Normal".

### "pensando" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Y está pensando: 'Te ha ido bien.

### "peor" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Un tacaño de lo peor—.

### "pequeña" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - La radio es muy pequeña: nadie la ve, y sólo yo la escucho.

### "pequeño" + ""K" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El pequeño "K", peleando por lo suyo.

### "pequeño" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Un minuto después, todo el mundo estaba en el barco pequeño: Gaspar, los tres chicos, Iván y yo.

### "periódico" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Lo leí en el periódico "la Semana".

### "permanecer" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - He votado por «permanecer».

### "perro" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Con un perro», escribe Marta.

### "persona" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Deja de mirarme como una persona "normal"!

### "pestañas" + "/" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Es húmedo y redondo, rodeado de pestañas/pelo.

### "piensas" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Vamos, viejo, sé que piensas "por qué le dije a este que podía pasar".

### "piratas" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Para empezar, sugiere que la Kira podría ser atacada por «piratas».

### "planetario" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Entiendo «planetario».

### "platos" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Después, todo el mundo puede leer lo que dice la señora Prado: «La mejor sopa de la ciudad es la del chico de los platos».

### "plaza" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - En la plaza "Vostania".

### "plebitos" + "--" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - A los plebitos -- Acá, mírame.

### "poco" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Mi mejor sonrisa no resulta persuasiva, ni un poco—.

### "poli" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¿Eres «poli»?

### "pondremos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Le pondremos "El Bar de Hasan".

### "poner" + "te" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Tengo que ponerte una inyección.

### "pongas" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Bueno, bueno, no te pongas "fufurufo".

### "porque" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Y porque "blá, blá, blá, los derechos humanos".

### "practicando" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Estás practicando "Huyendo por la Noche", ¿no es así?

### "preguntar" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Valerka, ¿no se debe preguntar "a dónde vas"?

### "preguntar" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Decidí que era mejor preguntar—.

### "pregunté" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —¿Este niño soy yo? —le pregunté—.

### "preguntó" + ""¿" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Tom lanzó la moneda y preguntó "¿cara o cruz?"

### "preocuparte" + "." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No creo que tengas nada de que preocuparte .

### "presentado" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Todavía no se había presentado—.

### "presión" + "-" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Sólo podemos resistir cierta presión - y después la nave será aplastada.

### "prestaré" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Anda, sé bueno y te prestaré "Las Mil y Una Noches".

### "principio" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - No parecía algo que pudiera funcionar al principio—.

### "problema" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Soy profesor de francés, pero tengo un problema: no sé hablar francés.

### "problema" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Es que hay otro problema», le digo.

### "procrastinar" + "–" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Deja de procrastinar–a partir de mañana.

### "profesor" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Pero es un buen profesor: con usted, nadie tiene miedo de hablar.

### "promoción" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Probablemente dos por promoción—.

### "pronunciar" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Puedes al menos pronunciar "nace un bebé"?

### "proyectando" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Estás proyectando "Tiburón" nuevamente?

### "pueblo" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Lo siento mucho —le dije a todo el pueblo—.

### "puede" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Él quiere bajar, pero no puede: el tren va muy rápido.

### "puerto" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Pueden llamarme «supervisor del puerto».

### "puertos" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¿Qué tiene de malo «mercancías de otros puertos»?

### "pulse" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Escriba su consulta en el recuadro de búsqueda y pulse "intro".

### "puros" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Debe ser una caja de puros "Virginia".

### "pólvora" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - El más común es la «pólvora».

### "que" + ""¿" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Cómo que "¿quién anda ahí"?

### "querido" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Tú la debiste de haber querido "de a feo", verdad?

### "quería" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Yo no quería "volver a empezar", pero tampoco volver a Hong Kong.

### "queso" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¿Cómo se dice «queso» en alemán?

### "quien" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Las máquinas no son «quien» y solo las personas piensan.

### "quiera" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Esto significa 'puedo hacer lo que quiera'.

### "quiere" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No quiere "congee".

### "quiero" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No quiero "Volver a la Tierra".

### "quiero" + "-" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - «Me pegas porque me odias» «No, te pego porque te quiero -respondió la chica».

### "quieto" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Le digo: 'quieto' y el dragón se queda quieto.

### "quién" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - La pregunta correcta no es 'qué', sino 'a quién'.

### "qué" + """" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿De qué ""ajá"" habla?

### "qué" + "¡" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Por qué¡ ¿Qué hacen?

### "radio" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Entonces escucho a una mujer por la radio:

### "raro" + "-" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Eres raro - Me gustas.

### "real" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Pero tú no eres real», escribo yo.

### "recita" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Sólo recita "Vande Mantram".

### "recordó" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - No te comprometes a nada hasta que se firme el contrato —me recordó—.

### "recuerdos" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Como podrán haber notado, todas contienen 'recuerdos'.

### "repetí" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Luego repetí "Beatrice Russo".

### "representar" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Podríamos representar "La casa de muñecas" de Ibsen!

### "representaste" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Te acuerdas de la primera vez que representaste "Adiós a mi concubina"?

### "requieran" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Hágale preguntas que requieran "sí" o "no" como respuesta.

### "resolver" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Un caso sin resolver, es un caso sin resolver "todavía".

### "responder" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿No puede responder "sí" o "no"?

### "responder" + ""¿" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Si no puedes responder "¿Qué hora es?"

### "respuesta" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Conocía la ruta de memoria y ya sabía la respuesta—.

### "restaurante" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Es camarera en el restaurante "Crimea".

### "rieron" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Se rieron—.

### "rock" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Él era el rey del rock'n'roll.

### "rodillas" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Preferimos morir de pie que vivir de rodillas ?

### "rojo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Verde es "sigue", rojo "paras"!

### "rollo" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Esto se llama 'cambio de rollo'.

### "río Han" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Bajo el tercer puente del río Han ?

### "sabio" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Para citar a un sabio "estudia para realizarte, no ser rico".

### "sale" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Ud. es uno de ésos de 'entra y sale'.

### "salida" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Primero encuentren a su 'amigo de salida'.

### "salir" + "-" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Vamos a salir - a menos que llueva.

### "salir" + "--" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Cómo un deseo va a salir --?

### "samba" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Y samba "pagode", tienen?

### "sandalias" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Washington nos llama la Rusia de las sandalias "lápot".

### "sea" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No creo que sea "limitado", señor Galanis, con todo respeto.

### "seas" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Y no me va a importar que seas "Héroe de la Unión Soviética".

### "secretas" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Secretas, porque eso de 'agentes secretas'.

### "sedite" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Pero ¿qué es un «sedite»?

### "seguridad" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Por su propia seguridad».

### "seguro" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Sí, pero mientras tanto "vamos a acompañarlo , es más seguro ".

### "seguros" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Mi marido trabajaba en los seguros "Mariquita".

### "semana" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Y así fue toda la semana: sacar agua, comer algo, dormir un poco y volver a sacar agua.

### "senado" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Las ideas de «senado» y «arancel» eran nuevas para mí.

### "sentamos" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Nos estrechamos las manos y nos sentamos—.

### "ser" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Sobre 'Sé todo lo que puedes ser'.

### "serio" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Está muy serio—.

### "será" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - La respuesta será "no".

### "será" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Siempre lo ha sido, y siempre así será'.

### "serás" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Tú serás "Tamako".

### "señor" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Haga la prueba señor "campesino", métase a su garaje en invierno.

### "señor" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - O «señor», si lo prefiere.

### "señora" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Ya sé que no son los amigos de mi hermano —me dice la señora—.

### "siempre" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Y Cenicienta y el príncipe vivieron felices para siempre'.

### "siendo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Qué garantía tengo de que seguiré siendo "yo"?

### "siendo" + ""¿" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Creo que mi gran pregunta sigue siendo "¿Por qué?"

### "siete" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Los «siete», claro, dejaban afuera a James y Janet.

### "siglas" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Qué significan las siglas "NTT"?

### "significa" + """" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Qué significa ""a nosotros""?

### "signo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Es el signo "más"?

### "sin" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No soporta que me siente a ver películas sin "contribuir".

### "sino" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No dijo "mandar al hospital", sino "te voy a llevar al hospital".

### "siquiera" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Sólo se fue, no dijo siquiera "hasta luego".

### "socios" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Eso funcionó porque compré la parte de mis socios».

### "software" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡Ha tardado, pero mi software "El tercer hombre" ya está listo!

### "soldado" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - El 'soldado' es un cargo de más responsabilidad.

### "soldados" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —¡Vámonos! —les dice a los soldados—.

### "soy" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «¿Eres un estudiante japonés?» «Sí, lo soy».

### "su" + ""Coloso" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Actúa también Big Daddy Don Bodines con su "Coloso".

### "su" + ""nombris" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Así es como es su "nombris".

### "suavemente" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ofréceme un par de ojos azules diciéndome suavemente "Te necesito".

### "subrayado" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ha subrayado "chocolate".

### "suelo" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Ahora está durmiendo en la cama, y yo estoy en el suelo».

### "supervisor" + "-" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Puedes describir la relación supervisor - subordinado ideal?

### "sushi" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Come el sushi "inari" primero.

### "sádico" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡A diferencia de tu padre el sádico "Hitler" Qureshi!

### "sé" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Puedo fingir que sé "Sweet Home Alabama".

### "sí" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - A veces digo «sí», aunque quiero decir «no».

### "sólo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Se rumorea que no eran sólo "campos de trabajo".

### "tabla" + "-" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ella solía ser una tabla - ¿Cuándo fue que se vino tan grande?

### "tan" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Es tan "verde".

### "tantos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Sabes por qué escribo tantos "Ping An"?

### "tarde" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Por favor, avise que llegaré tarde'.

### "tarde" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Y los domingos quiero dormir hasta tarde».

### "tarde" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —¡Lo encontré! —dijo Iván un poco más tarde—.

### "taxi" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Es un taxi "taxi", o un taxi simpático?

### "te" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Amanda, también me alegra verte», contestó.

### "teléfono" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Entonces, el teléfono: era Irene.

### "templo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿El templo "Orquidea"?

### "tenemos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No tenemos "Pola".

### "tener" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Te pueden arrestar sólo por tener "La Verdad" en tu casa.

### "tengo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Junto a mi cama tengo "El Código del Infante de Marina" y la Biblia.

### "tenía" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Dijiste que tenía "clase".

### "tenía" + "-" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Él tenía algo que yo no tenía - fe.

### "terminar" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Tengo que terminar "Ladrones".

### "termo" + "‑" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Una víbora de foseta termo‑sensible.

### "ti" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Si a ti "Mr. Pink" no te parece feo podemos cambiar.

### "tiempo" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Pero ha dicho 'Casi todo el tiempo'.

### "tiene" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Cree que Göring tiene "inteligencia creativa"?

### "tigre" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Podés decirle a un gato "tigre chico", tanto como a un tigre "gato grande".

### "toca" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Sí, toca "Sweet Caroline", ¿está bien?

### "tocar" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Pero tienen que tocar "Sweet Caroline".

### "todo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Hay que repetir todo "el gran decorado", con los extras.

### "todos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Han escrito todos "cebolla" así?

### "todos" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Se le había ocurrido por su cuenta mi idea de «registrarlos a todos».

### "tomarla" + "-" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Pero luego empezó a tomarla - ¡Y ahora está vibrante!

### "tomás" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Desde cuando tomás "tecito"?

### "torniquete" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Alguien acababa de terminar de ponerle un torniquete—.

### "traducir" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Habrá otra manera de traducir "comida" al albanés?

### "trajeran" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Esperó pacientemente a que lo trajeran—.

### "tranquila" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - A esas alturas estaba completamente tranquila—.

### "trata" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - De eso trata "True Blue".

### "tren" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Por la mañana tomaríamos el primer tren ?

### "triste" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Parecía muy triste—.

### "trío" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Nosotros semos los cuates del trío "Canta Recio".

### "turista" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Eres una 'turista'.

### "tú" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - En el primero estás tú: tu nombre y toda tu vida con ella.

### "tú" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Milkha ¿Eres tú ?

### "uf" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Oí un «uf» de aire expulsado, y él retrocedió medio paso de golpe.

### "unas" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Unas "Kolombias" del Perú y unas "Kolombias" hasta de Argentina.

### "unos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ahora sí que somos unos "sin techo".

### "usa" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - En español se usa "tú" al hablar con Dios.

### "usados" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Libros usados», decía el letrero.

### "uses" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No uses "descubrir" cuando quieres decir "inventar".

### "usted" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Es usted "Moonlight" Graham?

### "va" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - También es conocida como la Sala 'Viene y va'.

### "veces" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - No digo mil veces: 'Acabo de comprar un sombrero.'

### "venir" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Lo siento, pero quería venir "con su hermana".

### "venir" + "te" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Tienes que venirte conmigo.

### "ventaja" + "-" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ser calvo tiene al menos una ventaja - se ahorra mucho en champú.

### "ver" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Ayer te volví a ver ?

### "verbal" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Me pareció gracioso corregir el tiempo verbal—.

### "verbo" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El verbo "ser" tiene conjugación irregular en todos los idiomas.

### "verbos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El inglés no diferencia entre los verbos "ser" y "estar".

### "verdad" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Todo el mundo acepta la 'verdad' que le decimos.

### "verdad" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ella no es muy talentosa, ¿verdad ?

### "verdadero" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - O puede que nunca haya existido un verdadero "yo" para empezar.

### "verde" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Dije: 'Un día seré un policía del espacio verde'.

### "vez" + "." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El muchacho montó un caballo por primera vez .

### "vez" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «No, profesor, otra vez», me dijo Irene toda la tarde.

### "veía" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Siempre veía "Inspector Jefe" con mi padre.

### "vi" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - El Cine Buonasera Boa Vista, donde vi "Tiburón".

### "vi" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Y entonces lo vi: un niño pequeño, con comida en la mano.

### "vida" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Le dijimos: 'Así es la vida'.

### "viejo" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Los tres hombres se rieron; ahí había un chiste viejo—.

### "vimos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Ya vimos "la fuerza a través de la acción".

### "violento" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Usted llama a la hipótesis del golpe violento "improbable".

### "virgen" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Fue lo de 'virgen' lo que llamó la atención.

### "vos" + "¡" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - No envejeciste, sos vos¡ !

### "voz" + "—" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Creo que fue la primera vez que logré decirlo sin que se me quebrara la voz—.

### "vueltas" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Dar vueltas» es la expresión adecuada; no encontré la pregunta.

### "yo" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Se acabó el 'tú y yo'.

### "yo" + "." (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Me gusta hacer las cosas como las hago yo .

### "yo" + ":" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Parece que lo escribí yo: «Ella es Elena.

### "yo" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Pero lo hice yo», me dice.

### "zapatos" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - «Hoy el perro se comió mis zapatos», escribe.

### "¡" + "!" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No envejeciste, sos vos¡ !

### "¡" + "Cerdo" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡ Cerdo!

### "¡" + "Doctor" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¡ Doctor!

### "¡" + "No" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - No te muevas¡ No te conviene.

### "»" + "—" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - —El monstruo no puede decir «Leo» —me dice papá.

### "¿" + "A" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ A quién le dijiste "rata"?

### "¿" + "Café" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Café, azúcar, chocolate, dentífrico?

### "¿" + "Católico" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Católico?

### "¿" + "Comenzamos" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Comenzamos?

### "¿" + "CuáI" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ CuáI es el problema?

### "¿" + "Cuántos" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Cuántos conductores se han afiliado hasta ahora?

### "¿" + "Dónde" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Dónde pongo esto?

### "¿" + "Es" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Es éste el lugar correcto?

### "¿" + "Esto" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Esto es un sueño?

### "¿" + "Ocurre" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Ocurre algo?

### "¿" + "Otra" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Otra ronda?

### "¿" + "Oíste" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Oíste?

### "¿" + "Por" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Por qué grita ""hurra""?

### "¿" + "Querías" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Querías verme?

### "¿" + "Quiobas" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Quiobas?

### "¿" + "Quiobo" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Quiobo?

### "¿" + "Serías" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Serías tan amable?

### "¿" + "Siempre" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Siempre mientes?

### "¿" + "Son" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Son para mí?

### "¿" + "Sí" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Sí, qué?

### "¿" + "SóIo" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ SóIo uno?

### "¿" + "Usted" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Usted es?

### "¿" + "Vamos" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Vamos a verla?

### "¿" + "Vive" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Vive aquí la familia Nikitin?

### "¿" + "Yolanda" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿ Yolanda?

### "¿" + "de" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Hablaré con mis superiores, ¿ de acuerdo?

### "¿" + "no" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Yo no olvidé nada, ¿ no es así?

### "¿" + "vamos" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Oiga, ¿ vamos a dar una paseadita?

### "Éire" + "»" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Irlanda se llama «Éire» en gaélico irlandés.

### "Éramos" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Éramos "Warsaw" pero ahora somos "Joy Division".

### "él" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Para él "volver a empezar" tiene muchos significados.

### "él" + "'" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Creo que 'él' es más bien 'ella'.

### "ése" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - Dime dónde está ése "Akira".

### "éste" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Quién demonios es éste "Akira" del que todos hablan?

### "último" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Un último "que se jodan"?

### "‑" + "sensible" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Una víbora de foseta termo‑sensible.

### "‑" + "unidos" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¡Zoo‑unidos!

### "–" + "a" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Deja de procrastinar–a partir de mañana.

### "–" + "seltzer" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Alka–seltzer, ¿por qué?

### "—" + "Adrián" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Adrián.

### "—" + "Ah" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Ah, lo siento.

### "—" + "Ahí" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Ahí hay un hombre con una mujer.

### "—" + "Al" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Al final hiciste lo correcto —me dice Ricardo—.

### "—" + "Amparo" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Amparo se ríe—.

### "—" + "Así" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Así que para ti no soy nadie —me dice—.

### "—" + "Beto" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Beto, ¿dónde está el dinero?

### "—" + "Bien" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Bien, muy bien —me dice.

### "—" + "Bruno" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Bruno está arriba —me dice Diego—.

### "—" + "Capitán" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Capitán está muy mal —les digo.

### "—" + "Casi" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Casi.

### "—" + "Cuando" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Cuando yo esté muerto, ¿vas a vender la casa? —dice Ramón.

### "—" + "Diego" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Diego, te quiero —dice Clara—.

### "—" + "Diga" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Diga la verdad.

### "—" + "Dile" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Dile que la gente está esperando.

### "—" + "Dinero" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Dinero —me dijo—.

### "—" + "Dos" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Dos frascos es mucho —dijo la mujer—.

### "—" + "Ella" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Ella hace la comida para la fiesta, y estaba muy triste.

### "—" + "Emma" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Emma, ¿vamos a casa?

### "—" + "Encontré" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Encontré una carta en el examen —le dije.

### "—" + "Encontró" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Encontró la carta, ¿verdad? —me dijo—.

### "—" + "Esta" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Esta noche.

### "—" + "Estás" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Estás en casa.

### "—" + "Falta" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Falta el dinero de mi hotel —le digo a la policía—.

### "—" + "Fernando" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Fernando, ¿dónde está el hotel?

### "—" + "Germán" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Germán dice que usted se llevó el dinero en su maleta —le digo.

### "—" + "Había" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Había mucha gente, y olvidé la mitad de la canción —le digo—.

### "—" + "Hacer" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Hacer la comida para los niños de la escuela —me dice la mujer.

### "—" + "Hermano" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Hermano, hay una mujer aquí.

### "—" + "Hice" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Hice la cena todos los días, pero nadie vino a comer.

### "—" + "Irene" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Irene —le dije después—, necesito ayuda otra vez.

### "—" + "Javier" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Javier, sí estoy con alguien.

### "—" + "Jefe" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Jefe, Ramiro necesita un día libre a la semana, para estar con su hijo.

### "—" + "Jorge" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Jorge, ¿dónde está mi llave?

### "—" + "Lola" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Lola, ¿puedes venir conmigo? —le digo—.

### "—" + "Los" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Los dos —dice Ramiro—.

### "—" + "Maestra" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Maestra, ¿todavía tiene miedo?

### "—" + "Marcos" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Marcos, tu padre vino a hablar conmigo.

### "—" + "Marta" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Marta no es real, Andrés.

### "—" + "Mira" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Mira —me dice la mujer.

### "—" + "Mire" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Mire, esta es la carta de Damián.

### "—" + "Muchas" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Muchas gracias, hija —me dice—.

### "—" + "Mucho" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Mucho mejor, Daniel.

### "—" + "Necesito" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Necesito la foto, por favor.

### "—" + "Nuestra" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Nuestra casa está ahí abajo —dice—.

### "—" + "Nuria" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Nuria quiere irse por Teo —le digo—.

### "—" + "O" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —O la sopa de mi madre.

### "—" + "Otra" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Otra pulseada, ahora mismo —me dice—.

### "—" + "Pablo" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Pablo, hay que salir con Coco.

### "—" + "Paco" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Paco, ¿cuál es el trabajo?

### "—" + "Para" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Para la casa.

### "—" + "Perdió" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Perdió su trabajo, y no podía pagar la habitación.

### "—" + "Perdón" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Perdón, ya estoy aquí —le dije—.

### "—" + "Perfecto" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Perfecto —me dijo—.

### "—" + "Pilar" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Pilar, estoy en el hospital.

### "—" + "Pobre" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Pobre hombre —dice Vidal.

### "—" + "Primero" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Primero el examen —dice Ernesto—.

### "—" + "Profesor" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Profesor, soy yo.

### "—" + "Puedo" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Puedo hacerlo el año que viene —dice Pilar—.

### "—" + "Quiere" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Quiere estar aquí, con nosotros.

### "—" + "Quédate" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Quédate con nosotros —me dijo Alba—.

### "—" + "Rafael" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Rafael, ¿dónde está mi pelo?

### "—" + "Ramiro" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Ramiro, hay una crítica de comida en la mesa, y todavía no hay nada para comer.

### "—" + "Rosa" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Rosa, soy yo, Inés.

### "—" + "Siento" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Siento mucho lo de hace diez años —me dice al final—.

### "—" + "Silvia" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Silvia.

### "—" + "Sin" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Sin mi hija, no hay dinero —me dijo el rey.

### "—" + "Solo" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Solo un poco, Rafael, por favor.

### "—" + "Su" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Su marido dice que usted tiene razón —le digo—.

### "—" + "Sé" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Sé hacer la sopa de mi madre.

### "—" + "Sólo" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Sólo te quería ayudar —dice Ernesto.

### "—" + "Te" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Te quiero, Clara —dice Diego—.

### "—" + "Todavía" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Todavía tengo miedo —me dice—, pero quiero cantar una canción contigo.

### "—" + "Todo" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Todo nuestro dinero está en algún lugar de la casa —me dice—.

### "—" + "Tres" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Tres años con notas —dice—.

### "—" + "Una" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Una señora que no tenía agua en casa.

### "—" + "Va" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Va a poder caminar —me dice—.

### "—" + "Vargas" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Vargas quiere hablar contigo —le dijo a Tomás—.

### "—" + "Ve" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Ve a hacer el examen, hija —le dice Ernesto—.

### "—" + "Vega" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Vega y Damián eran amigos.

### "—" + "Vete" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Vete, Tomás —dijo—.

### "—" + "Vidal" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Vidal, falta el dinero del hotel.

### "—" + "Vive" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Vive aquí —me dice—.

### "—" + "anuncié" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Me gustaría conocerla —anuncié—.

### "—" + "comenté" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Desde luego, matamos a bastantes —comenté—.

### "—" + "concedió" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Ah, buen punto —concedió Saunders.

### "—" + "dicen" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —¡Sí! —dicen todos.

### "—" + "echó" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - El tipo de Spencerport —echó un vistazo al gallardete del K&K—.

### "—" + "empecé" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Tiene inmovilizada la mayor parte del dinero disponible de allí —empecé.

### "—" + "espetó" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Me dejaron sin nada de todo —espetó la dueña.

### "—" + "interrumpió" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Mandé a los de apoyo de la pasarela —interrumpió Henrison—.

### "—" + "no" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Sea lo que sea —no lo sabía.

### "—" + "observé" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Hay demasiadas disputas legales —observé—.

### "—" + "ordené" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Diviértase —ordené.

### "—" + "pregunta" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —¿Qué le pasa a ese cerdo? —pregunta el capitán.

### "—" + "prosiguió" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Pero te convendría más invertir en una participación —prosiguió.

### "—" + "su" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - La mujer —su negociadora— lleva dos cuchillos enormes en el chaleco.

### "—" + "yo" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Mi madre, Kira —yo soy Amanda Kirasdotr—, murió hace más tiempo.

### "—" + "Él" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Él no está, pero el pastel sí.

### "—" + "Óscar" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - —Óscar, Felipe puede pasar tres años en la cárcel.

### "”" + """ (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - “¿De dónde eran sus abuelos?” "Camerún."

### "”" + "Espera" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¿”Espera”?

### "”" + "Practicar" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¿”Practicar”?

### "”" + "Somos" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - ¿”Somos”?

### "…" + "?" (1 occurrences)
- Predicted: None
- Actual: Space
- Examples:
  - ¿Quién eres tú… ?

### "…" + "una" (1 occurrences)
- Predicted: Space
- Actual: None
- Examples:
  - Y mi primera condición es…una casa.

