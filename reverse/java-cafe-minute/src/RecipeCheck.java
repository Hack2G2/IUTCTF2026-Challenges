final class RecipeCheck {
    private static final String CAFE = "ITT{ncf_assce";
    private static final String EAU = "UCFu_aesn_ur}";

    static boolean accepts(String code) {
        StringBuilder cafe = new StringBuilder();
        StringBuilder eau = new StringBuilder();

        for (int i = 0; i < code.length(); i += 2) {
            cafe.append(code.charAt(i));
            if (i + 1 < code.length()) {
                eau.append(code.charAt(i + 1));
            }
        }
        return CAFE.contentEquals(cafe) && EAU.contentEquals(eau);
    }
}
